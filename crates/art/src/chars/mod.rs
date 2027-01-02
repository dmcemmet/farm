//! People: walking sprites (32x48) and three-quarter dialogue portraits (96x96).
//! Build, face shape, eye shape and signature garments all come from tags on `Look::acc`,
//! so each neighbour has their own silhouette rather than a recoloured template.
use crate::canvas::*;
use sim::data::Look;
use sim::Dir;
use std::f32::consts::{PI, TAU};

mod hats;
mod head;
use head::{head, tresses};

pub const CW: i32 = 32;

pub const CH: i32 = 48;

pub const PW: i32 = 96;

pub const PH: i32 = 96;

#[derive(Copy, Clone, PartialEq, Eq, Hash, Debug)]
pub enum Pose {
    Walk(u8),
    /// Walking with something for the hands to do, which are put as in `Reach`.
    Stride(u8, i8, i8, i8, i8),
    Swing(u8),
    Hold,
    Sit,
    Blink,
    /// Hands put somewhere, seated or not: left x, y and right x, y from the middle of the shoulders.
    Reach(bool, i8, i8, i8, i8),
    /// Hard at it, feet apart: how far bent, from -1 (drawn back) to 3 (right down), then hands as in `Reach`.
    Work(i8, i8, i8, i8, i8),
    /// Standing with a blank face and no ink: what `bust` enlarges and paints on.
    Bust,
}

pub(crate) fn feminine(l: &Look) -> bool {
    // the player says; for a neighbour it goes by the hair and clothes
    if l.has("fem") || l.has("masc") {
        return l.has("fem");
    }
    matches!(
        l.hair.as_str(),
        "ponytail"
            | "long"
            | "bob"
            | "bun"
            | "braid"
            | "pigtails"
            | "afro"
            | "updo"
            | "messybun"
            | "crownbraid"
            | "wild"
            | "locs"
            | "flow"
    ) || l.top == "dress"
}

// ------------------------------------------------------------------ sprites

/// Sprite proportions for a build: (head start, torso height, half shoulder, half waist, half hip)
pub(crate) fn body(b: &str) -> (i32, i32, i32, i32, i32) {
    match b {
        "child" => (18, 7, 4, 4, 4),
        "elder" => (14, 9, 5, 4, 5),
        "tall" => (9, 10, 5, 4, 4),
        "lanky" => (9, 10, 4, 3, 4),
        "petite" => (13, 8, 4, 3, 4),
        "broad" => (10, 10, 7, 5, 5),
        "stout" => (12, 10, 6, 7, 6),
        "stocky" => (12, 9, 6, 5, 5),
        "woman" => (11, 9, 5, 3, 4),
        "man" => (10, 10, 6, 4, 4),
        _ => (11, 9, 5, 4, 4),
    }
}

/// What a bend of `Pose::Work` does: the shoulders go this far forward and down, and the hips back and down.
pub fn bend(dir: Dir, n: i8) -> ((i32, i32), (i32, i32)) {
    match (dir, n) {
        (_, 0) => ((0, 0), (0, 0)),
        (Dir::Left | Dir::Right, ..=-1) => ((-3, 0), (1, 0)),
        (Dir::Left | Dir::Right, 1) => ((3, 1), (-1, 0)),
        (Dir::Left | Dir::Right, 2) => ((6, 4), (-2, 2)),
        (Dir::Left | Dir::Right, _) => ((8, 7), (-3, 4)),
        (_, ..=-1) => ((0, -1), (0, 0)),
        (_, 1) => ((0, 2), (0, 1)),
        (_, 2) => ((0, 4), (0, 2)),
        (_, _) => ((0, 7), (0, 4)),
    }
}

/// Bent right over sideways, the figure is drawn this far back in its frame so that the head fits; put it that much forward.
pub fn set_back(dir: Dir, pose: Pose) -> i32 {
    match (dir, pose) {
        (Dir::Right, Pose::Work(2.., ..)) => 5,
        (Dir::Left, Pose::Work(2.., ..)) => -5,
        _ => 0,
    }
}

/// One character frame. `Dir::Left` is produced by mirroring `Dir::Right`.
/// The row of a sprite the shoulders are on; the arms of `Pose::Reach` are measured from it.
pub fn shoulder(l: &Look) -> i32 {
    body(&l.build).0 + 12 + if l.build == "child" { 1 } else { 2 }
}
pub fn sprite(l: &Look, dir: Dir, pose: Pose) -> Img {
    if dir == Dir::Left {
        return sprite(l, Dir::Right, pose).flip();
    }
    let mut im = Img::new(CW, CH);
    let has = |s: &str| l.has(s);
    let (h0, th, sh, wa, hip) = body(&l.build);
    let child = l.build == "child";
    let (side, back) = (dir == Dir::Right, dir == Dir::Up);
    let walking = matches!(pose, Pose::Walk(_) | Pose::Stride(..));
    let f = if let Pose::Walk(f) | Pose::Stride(f, ..) = pose { f % 4 } else { 0 };
    let step = walking && f % 2 == 1;
    let bob = if step { -1 } else { 0 };
    let c = 16;
    let sit = matches!(pose, Pose::Sit | Pose::Reach(true, ..));
    let busy = matches!(pose, Pose::Swing(_) | Pose::Hold | Pose::Stride(..) | Pose::Reach(..) | Pose::Work(..));
    let set = matches!(pose, Pose::Work(..)); // feet planted apart
                                              // seated, the body comes down until the legs fold
    let drop =
        if sit { (CH - 3 - (h0 + 12 + if child { 1 } else { 2 } + th) - if child { 5 } else { 7 }).clamp(0, 7) } else { 0 };
    let hy = h0 + bob + drop; // crown of the skull
    let hh = 12;
    let ny = hy + hh; // neck
    let ty = ny + if child { 1 } else { 2 }; // shoulders
    let gy = CH - 3;
    let ly = ty + th;
    let (skin, top, bot, und) = (ramp(l.skin), ramp(l.topcol), ramp(l.bottom), ramp(l.under));
    let shoe = ramp(if has("tallboots") {
        0x7a4a2c
    } else if l.bottom == 0x2a2a34 {
        0x6a4a34
    } else {
        0x54382c
    });
    // red, unless it would be lost on what you have on
    let red = |c: u32| (c >> 16 & 255) > (c >> 8 & 255) * 2;
    let accent = ramp(if has("you") && red(l.topcol) { 0xd8a040 } else { 0xd84c48 });
    // winter: a coat over everything, mittens, and a scarf of the same wool
    let coat = l.warm.as_ref().filter(|w| w.cut != "scarf");
    let (cloth, wool) = (ramp(coat.map_or(0, |w| w.coat)), ramp(l.warm.as_ref().map_or(0, |w| w.wool)));
    let robe = l.top == "robe" || l.top == "dress";
    let hs = l.hair.as_str();

    // ---- behind the body: capes, long hair, wings, lute ----
    let cape = has("cape");
    let cc = ramp(if child {
        0xd84c48
    } else if hs == "wild" {
        0x5a5468
    } else {
        0x38405a
    });
    if has("wings") && !back {
        wings(&mut im, ty, side)
    }
    if cape && !back {
        let w = sh + 1;
        for y in ty..ty + th + 5 {
            let k = (y - ty) / 5;
            let (a, b) = if side { (c - 5 - k - step as i32, c) } else { (c - w - k, c + w + k) };
            for x in a..b {
                im.set(x, y, if (x + k) % 4 == 0 { cc[0] } else { cc[1] })
            }
        }
    }
    if has("lute") && !back && !busy {
        {
            let w = ramp(0xb87840);
            let (x, y) = (c as f32 - 7.5, ty as f32 + 7.0);
            im.ell(x, y + 1.0, 3.6, 4.2, w[2]);
            im.ell(x + 1.0, y - 2.4, 2.4, 3.0, w[2]);
            im.ell(x - 0.8, y + 0.4, 1.2, 1.2, w[0]);
            im.rect(c - 11, ty + 9, 1, 3, w[3]);
            im.rect(c - 8, ty + 11, 4, 1, w[1])
        }
        if !side {
            im.line(c + 6, ty - 1, c + 9, ty - 6, ramp(0x7a4a30)[2]);
            im.rect(c + 8, ty - 8, 3, 2, ramp(0x7a4a30)[1])
        }
    }
    // two scabbards crossed on the back, with a hilt up over each shoulder; only the plain one when the silver is out
    let drawn = has("onesword");
    let blades = |im: &mut Img| {
        for (k, (wrap, steel)) in [(0x6a4630u32, 0xd8dce0u32), (0x3c3430, 0x9c9488)].into_iter().enumerate().skip(drawn as usize)
        {
            let k = k as i32;
            let (dx, dy) = if side && !drawn {
                (-6 - k * 3, k * 2)
            } else if side {
                (-7, 1)
            } else {
                (0, 0)
            };
            let over = |x: i32| if k == 1 { 2 * c - 2 - x } else { x };
            let at = |t: i32| {
                let y = ty - 7 + dy + t;
                if side {
                    (c + dx - t / 7 + 1, y)
                } else if back {
                    (over(c + 10 - t * 4 / 5), y - 1)
                } else {
                    (over(c - 12 + t / 2), y - 1)
                }
            };
            let long = if back {
                19
            } else if side {
                20
            } else {
                6
            };
            for t in 0..long {
                let (x, y) = at(t);
                let col = match t {
                    0 => rgb(steel),
                    1..=4 => rgb(wrap),
                    5 => rgb(steel),
                    _ => tone(rgb(0x4a3a30), if t % 5 == 0 { -0.9 } else { 0.2 }),
                };
                im.rect(x - (t == 5) as i32, y, 2 + (t == 5) as i32 * 2, 1, col)
            }
        }
    };
    if (drawn || has("twoswords")) && !back && pose != Pose::Bust {
        blades(&mut im)
    }
    let blen = match hs {
        "long" | "flow" => 21,
        "wild" => 19,
        "tied" => 17,
        "wavy" => 14,
        "locs" => 16,
        "bob" => 12,
        "curly" => 11,
        _ => 0,
    };
    if !back && blen > 11 {
        let mut h = Img::new(CW, CH);
        tresses(&mut h, hs, c, hy, blen, side, step as i32 * if f == 1 { 1 } else { -1 });
        let r = ramp(l.haircol);
        for y in 0..CH {
            for x in 0..CW {
                if h.on(x, y) {
                    h.set(x, y, if (x * 5 + y / 6) % 3 == 0 { r[0] } else { r[1] })
                }
            }
        }
        im.blit(&h, 0, 0);
    }

    // ---- legs ----
    let short = has("shorts") && !robe;
    let skirt = has("skirt") && !robe;
    let shin = if short || skirt { &skin } else { &bot };
    let boot = if has("tallboots") { 5 } else { 2 };
    let leg = |im: &mut Img, x: i32, off: i32, lift: i32, dark: bool, w: i32| {
        for y in ly..gy - lift {
            let t = (y - ly) as f32 / (gy - ly) as f32;
            let xx = x + (off as f32 * t).round() as i32;
            let sho = y >= gy - lift - boot;
            let bare = short && y > ly + 4 || skirt;
            let r = if sho {
                &shoe
            } else if bare {
                &skin
            } else {
                &bot
            };
            let hem = y + 1 == gy - lift - boot;
            let w = if side && t > 0.35 && !sho { w - 1 } else { w };
            for k in 0..w {
                im.set(
                    xx + k,
                    y,
                    r[if hem {
                        1 - dark as usize
                    } else if dark {
                        1 - (k == w - 1) as usize
                    } else if k == 0 && w > 3 {
                        3
                    } else if k == w - 1 {
                        1
                    } else {
                        2
                    }],
                )
            }
        }
        let xx = x + off;
        if side {
            im.rect(xx, gy - lift - 2, w + 1, 2, shoe[if dark { 1 } else { 2 }])
        }
        im.rect(xx, gy - lift - 1, w + side as i32, 1, shoe[0]);
    };
    if sit {
        let w = if hip > 4 { 4 } else { 3 };
        if side {
            im.rect(c - 3, ly, 9, 4, bot[2]);
            im.rect(c - 3, ly, 9, 1, bot[3]);
            im.rect(c - 3, ly + 3, 5, 1, bot[1]);
            im.rect(c + 3, ly + 4, 3, (gy - ly - 6).max(0), shin[1]);
            im.rect(c + 3, gy - 2, 4, 1, shoe[2]);
            im.rect(c + 3, gy - 1, 5, 1, shoe[0])
        } else {
            for x in [c - 1 - w, c + 1] {
                im.rect(x, ly, w, 3, bot[3]);
                im.rect(x + w - 1, ly, 1, 3, bot[2]);
                im.rect(x, ly + 3, w, (gy - ly - 5).max(0), shin[1]);
                im.rect(x, gy - 2, w, 1, shoe[2]);
                im.rect(x, gy - 1, w, 1, shoe[0])
            }
            im.rect(c - 1, ly, 2, 3, bot[1])
        }
    } else if side {
        let (a, b) = if walking {
            [(0, 0), (5, -5), (0, 0), (-5, 5)][f as usize]
        } else if set {
            (4, -4)
        } else {
            (0, 0)
        };
        leg(&mut im, c - 2, b, (b < 0 && !set) as i32, true, 4);
        leg(&mut im, c - 2, a, (a < 0) as i32, false, 4)
    } else {
        let w = if hip > 4 { 4 } else { 3 };
        let (a, b) = if walking { [(0, 0), (2, 0), (0, 0), (0, 2)][f as usize] } else { (0, 0) };
        let wide = 2 * set as i32;
        leg(&mut im, c - 1 - w, -wide, a, false, w);
        leg(&mut im, c + 1, wide, b, false, w);
        im.rect(c - 1, ly, 2, 2, bot[1])
    }

    // ---- torso ----
    let main = match l.top.as_str() {
        "overalls" | "apron" => &und,
        _ => &top,
    };
    let half = |y: i32| -> (i32, i32) {
        let t = y as f32 / th as f32;
        let v =
            if t < 0.55 { sh as f32 + (wa - sh) as f32 * t / 0.55 } else { wa as f32 + (hip - wa) as f32 * (t - 0.55) / 0.45 };
        let v = v.round() as i32;
        if side {
            let d = (v * 2 / 3).max(3) + (v > 5) as i32;
            (d, d - (l.build == "stout" && t < 0.3) as i32)
        } else {
            (v, v)
        }
    };
    for y in 0..th {
        let (a, b) = half(y);
        let (a, b) = if y == 0 { (a - 1, b - 1) } else { (a, b) };
        for x in -a..b {
            im.set(
                c + x,
                ty + y,
                if x >= b - 2 {
                    main[1]
                } else if x == -a {
                    main[3]
                } else if y == th - 1 {
                    main[1]
                } else {
                    main[2]
                },
            )
        }
    }
    let (wl, wr) = half(th - 1);
    if robe {
        let hem = gy - if l.top == "robe" || has("gown") { 1 } else { 4 };
        let flare = if has("gown") { 4 } else { 3 };
        for y in ly - 2..hem {
            let k = (y - ly + 2) * flare / 10;
            let sw = if step && y > hem - 5 {
                if f == 1 {
                    1
                } else {
                    -1
                }
            } else {
                0
            };
            let (a, b) = (c - wl - k, c + wr + k);
            for x in a..b {
                im.set(
                    x + sw,
                    y,
                    if y == hem - 1 {
                        und[2]
                    } else if x > b - 3 {
                        top[1]
                    } else if (x - a) % 4 == 3 {
                        top[1]
                    } else if x == a {
                        top[3]
                    } else {
                        top[2]
                    },
                )
            }
        }
        if has("pattern") {
            for y in ly..hem - 1 {
                if (y - ly) % 4 == 1 {
                    for x in 0..CW {
                        if im.get(x, y) == top[2] && x % 3 != 0 {
                            im.set(x, y, rgb(0xffe080))
                        }
                    }
                }
            }
        }
    }
    if skirt {
        let hem = if sit { ly + 4 } else { gy - 6 };
        for y in ly - 1..hem {
            let k = (y - ly + 2) / 3;
            let sw = if step && y > hem - 4 { 3 - 2 * f } else { 0 };
            let (a, b) = (c - wl - k, c + wr + k + (sit && side) as i32 * 3);
            for x in a..b {
                let p = if y == hem - 1 || x > b - 3 {
                    bot[1]
                } else if x == a || y == ly - 1 {
                    bot[3]
                } else if (x - a) % 3 == 2 && y > ly + 1 {
                    mix(bot[1], bot[2], 0.4)
                } else {
                    bot[2]
                };
                im.set(x + sw as i32, y, p)
            }
        }
    }
    let fc = if side { c + wr - 2 } else { c }; // front centre line
    if !back {
        match l.top.as_str() {
            "vest" => {
                let w = if side { 1 } else { 2 };
                im.rect(fc - w, ty, w * 2, th, und[2]);
                im.rect(fc - w - 1, ty, 1, th, top[1]);
                if !side {
                    im.rect(fc + w, ty, 1, th, top[0]);
                    im.set(fc, ty + 4, und[0]);
                    im.set(fc, ty + 7, und[0])
                }
            }
            "coat" => {
                im.rect(fc - 1, ty, 2, th, und[2]);
                im.set(fc - 2, ty, top[4]);
                im.set(fc - 2, ty + 1, top[4]);
                im.set(fc - 2, ty + 2, top[3]);
                if !side {
                    im.set(fc + 1, ty, top[3]);
                    im.set(fc + 1, ty + 1, top[3])
                }
                for y in 0..4 {
                    im.rect(c - wl, ly + y, wl - 1, 1, top[2]);
                    im.rect(c - wl, ly + y, 1, 1, top[3]);
                    if !side {
                        im.rect(c + 1, ly + y, wr - 1, 1, top[1])
                    }
                }
            }
            "overalls" => {
                let w = if side { 2 } else { sh - 1 };
                im.rect(fc - w, ty + 3, w * 2, th - 3, top[2]);
                im.rect(fc + w - 2, ty + 3, 2, th - 3, top[1]);
                im.rect(c - wl, ty + 6, wl + wr, th - 6, top[2]);
                im.rect(c + wr - 2, ty + 6, 2, th - 6, top[1]);
                if !side {
                    im.rect(fc - w, ty, 1, 4, top[3]);
                    im.rect(fc + w - 1, ty, 1, 4, top[1]);
                    im.set(fc - w, ty + 3, rgb(0xffd860));
                    im.set(fc + w - 1, ty + 3, rgb(0xffd860));
                    im.rect(fc - 1, ty + 5, 3, 1, top[0])
                }
            }
            "apron" => {
                let w = if side { 2 } else { sh - 1 };
                if !side {
                    for x in [fc - w + 1, fc + w - 2] {
                        im.rect(x, ty, 1, 3, top[1])
                    }
                }
                im.rect(fc - w + 1, ty + 2, w * 2 - 2, 4, top[2]);
                im.rect(fc - w + 1, ty + 2, w * 2 - 2, 1, top[3]);
                im.rect(fc + w - 2, ty + 3, 1, 3, top[1]);
                im.rect(c - wl, ty + 6, wl + wr, 1, top[1]);
                let end = ty + th + 5;
                for y in ty + 7..end {
                    let k = (y > ty + 9 && !side) as i32;
                    let (a, b) = (fc - w - k - side as i32 * 2, fc + w + k);
                    for x in a..b {
                        im.set(
                            x,
                            y,
                            if y == end - 1 || x == b - 1 {
                                top[1]
                            } else if x == a {
                                top[3]
                            } else if !side && (x - fc == -w + 1 || x - fc == w - 2) && y > ty + 9 {
                                mix(top[1], top[2], 0.4)
                            } else {
                                top[2]
                            },
                        )
                    }
                }
                if !side {
                    im.rect(fc - 2, ty + 8, 4, 3, mix(top[1], top[2], 0.45));
                    im.rect(fc - 2, ty + 8, 4, 1, top[1])
                }
            }
            "sweater" => {
                for x in -wl..wr {
                    let k = (x + 20) % 3;
                    im.over(c + x, ty + 4 - (k == 1) as i32, top[4]);
                    im.over(c + x, ty + 7 - (k == 0) as i32, top[4])
                }
                im.rect(c - wl, ly - 1, wl + wr, 1, top[0])
            }
            "robe" => {
                im.rect(fc, ty, 1, th + 5, und[2]);
                im.rect(c - wl, ly - 3, wl + wr, 1, und[2]);
                im.set(fc, ly - 3, rgb(0xffe080))
            }
            "dress" => {
                im.rect(c - wl, ly - 3, wl + wr, 1, und[2]);
                if !side {
                    im.rect(c - 4, ty, 8, 1, und[3]);
                    im.rect(c - 3, ty + 1, 6, 1, und[2]);
                    im.rect(c - 1, ty, 2, 1, skin[2]);
                    if child {
                        im.rect(c - 2, ty + 1, 4, 1, rgb(0xf2c25a));
                        im.rect(c - 1, ty + 2, 2, 1, rgb(0xd09a38))
                    }
                }
            }
            _ => {
                im.set(fc - 1, ty, und[2]);
                im.set(fc, ty, und[2]);
                im.set(fc, ty + 3, top[0]);
                im.set(fc, ty + 6, top[0])
            }
        }
    } else {
        match l.top.as_str() {
            "overalls" => {
                im.rect(c - wl, ty + 6, wl + wr, th - 6, top[2]);
                im.line(c - 3, ty, c + 1, ty + 6, top[1]);
                im.line(c + 2, ty, c - 2, ty + 6, top[2])
            }
            "apron" => {
                im.rect(c - wl, ty + 6, wl + wr, 1, top[2]);
                im.rect(c - 2, ty + 7, 2, 3, top[2]);
                im.rect(c + 1, ty + 7, 2, 2, top[1])
            }
            "coat" => {
                for y in 0..4 {
                    im.rect(c - wl, ly + y, wl + wr, 1, top[2]);
                    im.set(c, ly + y, top[0])
                }
                im.rect(c - 2, ty + 5, 4, 1, top[0])
            }
            "dress" => {
                im.rect(c - wl, ly - 3, wl + wr, 1, und[2]);
                im.rect(c - 1, ly - 3, 2, 3, und[2]);
                im.set(c - 2, ly - 2, und[1]);
                im.set(c + 1, ly - 2, und[1])
            }
            "robe" => {
                im.rect(c - wl, ly - 3, wl + wr, 1, und[2]);
                im.rect(c, ly - 2, 1, 5, und[1])
            }
            "vest" => {
                im.rect(c, ty + 2, 1, th - 3, top[1]);
                im.rect(c - 2, ty + 6, 4, 1, top[0])
            }
            "sweater" => {
                for x in -wl..wr {
                    let k = (x + 20) % 3;
                    im.over(c + x, ty + 4 - (k == 1) as i32, top[4])
                }
                im.rect(c - wl, ly - 1, wl + wr, 1, top[0])
            }
            "shirt" => {
                im.rect(c - sh + 1, ty + 2, sh * 2 - 2, 1, top[1]);
                im.rect(c, ty + 3, 1, th - 3, mix(top[1], top[2], 0.5))
            }
            _ => {}
        }
    }
    if has("plaid") {
        for y in 0..th {
            for x in -wl - 2..wr + 2 {
                let p = im.get(c + x, ty + y);
                if (p == top[2] || p == top[1]) && (y % 4 == 1 || (x + 20) % 4 == 1) {
                    im.set(
                        c + x,
                        ty + y,
                        if y % 4 == 1 && (x + 20) % 4 == 1 { rgb(0xf0c898) } else { mix(p, rgb(0x3a1c2c), 0.5) },
                    )
                }
            }
        }
    }
    if has("suspenders") {
        let s = rgb(0x5a3c2c);
        if side {
            im.rect(c, ty, 1, th, s)
        } else {
            im.rect(c - 3, ty, 1, th, s);
            im.rect(c + 2, ty, 1, th, s)
        }
    }
    if has("belt") || has("toolbelt") || l.top == "vest" {
        im.rect(c - wl, ly - 1, wl + wr, 1, rgb(0x5a3828));
        im.set(fc, ly - 1, rgb(0xf0c850))
    }
    if has("toolbelt") {
        im.rect(c - wl - 1, ly, 3, 4, rgb(0x9a6438));
        im.rect(c - wl, ly - 2, 1, 3, rgb(0xd8dce8));
        if !side {
            im.rect(c + wr - 1, ly, 2, 3, rgb(0x7a4c2c))
        }
    }
    if has("satchel") {
        im.line(c - 4, ty, c + 4, ly, rgb(0x6a4028));
        im.rect(c + 3, ly - 2, 5, 5, rgb(0x9a5c34));
        im.rect(c + 3, ly - 2, 5, 2, rgb(0xc07c48));
        im.set(c + 5, ly, rgb(0xf0c850))
    }
    if has("rope") {
        for k in 0..th + 1 {
            let x = if side { c + 2 - k * 2 / 3 } else { c + 4 - k };
            if side && x < c - wl {
                break;
            }
            im.set(x, ty + k, rgb(if k % 2 == 0 { 0xe8d0a0 } else { 0xb08c58 }));
            im.set(x + 1, ty + k, rgb(if k % 2 == 0 { 0xc8a870 } else { 0xe8d0a0 }))
        }
    }
    if has("patches") {
        im.rect(c - 3, ly + 1, 2, 2, rgb(0xb89060));
        im.rect(c + 1, ty + 4, 2, 2, rgb(0x9a7a50))
    }
    if (has("yarn")) && !back {
        im.ball(c as f32 - wl as f32, ly as f32 + 1.0, 2.4, 2.4, 0x60b0c8)
    }
    if let Some(w) = coat {
        let fur = ramp(w.trim);
        let cloak = w.cut == "cloak";
        let long = if sit {
            3
        } else if w.cut == "parka" {
            if child {
                2
            } else {
                4
            }
        } else {
            (gy - ly) * 2 / 3
        };
        for y in ty..ly + long {
            let d = y - ty;
            let (mut a, mut b) = half(d.min(th - 1));
            let skirted = if robe && y > ly - 3 { (y - ly + 2) * 3 / 10 + 1 } else { 0 };
            let out = if cloak { d / 5 + if side { 1 } else { 0 } } else { (d > 1) as i32 + (y > ly + 4) as i32 };
            if cloak && !side {
                (a, b) = (a.max(sh), b.max(sh))
            }
            (a, b) = (a + out.max(skirted), b + out.max(skirted));
            let sw = if step && y > ly + 3 {
                if f == 1 {
                    1
                } else {
                    -1
                }
            } else {
                0
            };
            let hem = y == ly + long - 1;
            for x in -a..b {
                let k = if x >= b - 2 || (cloak && (x + 40) % 5 == 0 && d > 4) {
                    1
                } else if x == -a {
                    3
                } else {
                    2
                };
                let furry = hem && w.cut != "long";
                im.set(
                    c + x + sw,
                    y,
                    if furry { fur[if (x + y) % 2 == 0 { k } else { k + 1 }] } else { cloth[if hem { 1 } else { k }] },
                )
            }
            // where it closes
            if !back && !hem {
                im.set(fc + sw - 1, y, cloth[0]);
                if cloak && d < 4 {
                    im.set(fc - 1, y, fur[2])
                } else if !cloak && d % 3 == 2 && y < ly + 3 {
                    im.set(fc, y, fur[3]);
                    if w.cut == "long" && !side {
                        im.set(fc - 3, y, fur[2])
                    }
                }
            } else if back && !hem && y > ly - 1 && !cloak {
                im.set(c + sw, y, cloth[0])
            }
        }
        if w.cut == "long" {
            let (a, b) = half(th - 2);
            im.rect(c - a - 1, ly - 1, a + b + 2, 1, cloth[0]);
            if !back {
                im.set(fc, ly - 1, fur[3])
            }
        } else if w.cut == "parka" && !side && !back && !child {
            for x in [fc - wl, fc + 2] {
                im.rect(x, ly, wl - 2, 1, cloth[0])
            }
        }
        // the collar, turned up
        let n = if side { 4 } else { sh - if w.cut == "long" { 1 } else { 0 } };
        for y in 0..if w.cut == "long" { 1 } else { 2 } {
            for x in -n..n {
                im.set(
                    c + x,
                    ty + y,
                    if w.cut == "long" { cloth[3] } else { fur[1 + ((x + y) % 2 == 0) as usize + (x < 1) as usize] },
                )
            }
        }
    }
    if cape && back {
        for y in ty..ty + th + 6 {
            let k = (y - ty) / 5;
            let sw = if step && y > ty + 8 {
                if f == 1 {
                    1
                } else {
                    -1
                }
            } else {
                0
            };
            for x in c - sh - k..c + sh + k {
                im.set(
                    x + sw,
                    y,
                    if (x + k) % 4 == 0 {
                        cc[1]
                    } else if x > c + 2 {
                        cc[1]
                    } else {
                        cc[2]
                    },
                )
            }
        }
    }
    if has("lute") && back {
        // slung across the back, neck over the shoulder
        let w = ramp(0xb87840);
        let (x, y) = (c as f32 - 1.0, ty as f32 + 7.0);
        im.line(c + 2, ty + 3, c + 7, ty - 4, rgb(0x5e3a28));
        im.line(c + 3, ty + 3, c + 8, ty - 4, rgb(0x7a4a30));
        im.ell(x, y + 1.0, 4.4, 4.0, w[1]);
        im.ell(x - 0.6, y + 0.6, 3.6, 3.2, w[2]);
        im.rect(c - 4, ty + 6, 2, 3, w[3]);
        im.rect(c - 1, ty + 5, 1, 6, w[1]);
    }
    if (drawn || has("twoswords")) && back {
        blades(&mut im)
    }
    if has("wings") && back {
        wings(&mut im, ty, false)
    }

    // ---- bending: everything so far folds at the waist and the knees, and the rest goes where the shoulders went ----
    let (mut c, mut ty, mut ny, mut hy, mut fc) = (c, ty, ny, hy, fc);
    if let Pose::Work(n, ..) = pose {
        let ((sx, sy), (px, py)) = bend(dir, n);
        let room = set_back(dir, pose);
        let (s, h, g) = ((ty + sy) as f32, (ly + py) as f32, gy as f32);
        let mut o = Img::new(CW, CH);
        for y in 0..CH {
            let v = y as f32;
            let (from, off) = if v < s {
                (v - sy as f32, sx as f32)
            } else if v < h {
                let k = (v - s) / (h - s);
                (ty as f32 + k * th as f32, sx as f32 + k * (px - sx) as f32)
            } else if v < g {
                let k = (v - h) / (g - h);
                (ly as f32 + k * (gy - ly) as f32, px as f32 * (1.0 - k))
            } else {
                (v, 0.0)
            };
            for x in 0..CW {
                let p = im.get(x + room - off.round() as i32, from as i32);
                if p >> 24 != 0 {
                    o.set(x, y, p)
                }
            }
        }
        im = o;
        // the head hangs a little further still
        let nod = (n > 1) as i32;
        c += sx - room;
        fc += sx - room;
        ty += sy;
        ny += sy;
        hy += sy + nod * if side { 1 } else { 2 };
    }

    // ---- arms ----
    let bare = has("bareforearms");
    let cut = if bare {
        0.3
    } else if has("rolled") {
        0.5
    } else {
        0.76
    };
    let hand = if coat.is_some() { &wool } else { &skin };
    let wide = matches!(l.build.as_str(), "broad" | "stout" | "stocky") as i32;
    let slv = match l.top.as_str() {
        _ if coat.is_some() => &cloth,
        "vest" | "overalls" | "apron" => &und,
        _ => &top,
    };
    let arm = |im: &mut Img, x0: f32, y0: f32, x1: f32, y1: f32, dark: bool| {
        for i in 0..=9 {
            let t = i as f32 / 9.0;
            let (x, y) = ((x0 + (x1 - x0) * t).round() as i32, (y0 + (y1 - y0) * t).round() as i32);
            let r = if t > cut { hand } else { slv };
            let k = 2 - dark as usize;
            let w = 2 + (wide > 0 && t < 0.75) as i32;
            im.rect(x, y, w, 2, r[k]);
            im.rect(x + w - 1, y, 1, 2, r[k - 1]);
            if cut < 0.7 && (t - cut).abs() < 0.08 {
                im.rect(x, y, w, 1, slv[3])
            }
        }
    };
    let ya = ty as f32 + 1.0;
    let len = if child { 5.0 } else { th as f32 - 2.0 };
    let (xl, xr) = ((c - sh - 1 - wide) as f32, (c + sh - 1) as f32);
    match pose {
        Pose::Swing(0) if side => arm(&mut im, c as f32 - 2.0, ya, c as f32 - 10.0, ya - 7.0, false),
        Pose::Swing(k) => {
            if side {
                let (x, y) = [(c as f32 - 5.0, -6.0), (c as f32 + 7.0, 0.0), (c as f32 + 6.0, 6.0)][k.min(2) as usize];
                arm(&mut im, c as f32 - 1.0, ya, x, ya + y, false)
            } else {
                let y = [-8.0, 1.0, 6.0][k.min(2) as usize];
                let i = if k == 0 { -3.0 } else { 3.0 };
                arm(&mut im, xl, ya, xl + i, ya + y, false);
                arm(&mut im, xr, ya, xr - i, ya + y, true)
            }
        }
        Pose::Stride(_, lx, ly, rx, ry) | Pose::Reach(_, lx, ly, rx, ry) | Pose::Work(_, lx, ly, rx, ry) => {
            let at = |x: i8, y: i8| (c as f32 + x as f32, ty as f32 + y as f32);
            let (l, r) = (at(lx, ly), at(rx, ry));
            if side {
                arm(&mut im, c as f32 - 0.5, ya, l.0, l.1, true);
                arm(&mut im, c as f32 - 1.5, ya, r.0, r.1, false)
            } else {
                arm(&mut im, xl, ya, l.0 - 1.0, l.1, false);
                arm(&mut im, xr, ya, r.0 - 1.0, r.1, true)
            }
        }
        Pose::Hold => {
            if side {
                arm(&mut im, c as f32 + 1.0, ya, c as f32 + 10.0, ya - 9.0, false);
                im.rect(c + 10, ty - 11, 2, 3, hand[2])
            } else {
                arm(&mut im, xl, ya, c as f32 - 11.0, ya - 8.0, false);
                arm(&mut im, xr, ya, c as f32 + 9.0, ya - 8.0, true);
                for x in [c - 10, c + 8] {
                    im.rect(x, ty - 11, 2, 4, hand[2])
                }
            }
        }
        _ => {
            let s = if walking { [0.0, 1.0, 0.0, -1.0][f as usize] } else { 0.0 };
            if side {
                arm(&mut im, c as f32 - 1.5, ya, c as f32 - 1.5 - s * 3.5, ya + len - s.abs(), false)
            } else {
                arm(&mut im, xl, ya, xl, ya + len - s, false);
                arm(&mut im, xr, ya, xr, ya + len + s, true)
            }
        }
    }
    if has("book") && !busy && !back {
        let x = if side { c } else { c - sh - 2 };
        im.rect(x, ty + 5, 5, 5, rgb(0x4a78a8));
        im.rect(x + 1, ty + 9, 4, 1, rgb(0xfff4e0))
    }
    if has("magnifier") && !busy && !back {
        let x = if side { c + 2 } else { c + sh };
        let (x, y) = (x + 1, ty - 1);
        let g = rgb(0xe0b040);
        im.rect(x + 1, y, 3, 1, g);
        im.rect(x + 1, y + 4, 3, 1, g);
        im.rect(x, y + 1, 1, 3, g);
        im.rect(x + 4, y + 1, 1, 3, g);
        im.rect(x + 1, y + 1, 3, 3, rgb(0xb4dce8));
        im.set(x + 1, y + 1, 0xffff_ffff);
        im.rect(x + 1, y + 5, 1, 3, rgb(0x7a4c2c))
    }

    // ---- neck, collars ----
    let hx = c;
    im.rect(hx - 2, ny - 1, 4, ty - ny + 2, skin[1]);
    im.rect(hx - 2, ny - 1, 1, ty - ny + 2, skin[2]);
    if !back && !matches!(l.top.as_str(), "sweater") {
        im.set(hx - 1, ty, skin[2]);
        im.set(hx, ty, skin[2])
    }
    if l.top == "sweater" {
        im.rect(c - 3, ty - 1, 6, 2, top[3]);
        im.rect(c + 1, ty - 1, 2, 2, top[1])
    }
    if has("neckerchief") {
        let r = ramp(match l.topcol {
            0x2f6f8f => 0xe8a838,
            0x4a6aa0 => 0xc84838,
            _ => 0x4a90a8,
        });
        im.rect(c - 3, ty - 1, 6, 2, r[2]);
        im.rect(c + 1, ty - 1, 2, 2, r[1]);
        if !back {
            im.rect(fc - 1, ty + 1, 2, 2, r[3])
        }
    }
    let muffled = l.warm.as_ref().is_some_and(|w| w.cut != "cloak");
    if has("scarf") || muffled {
        let accent = if muffled { wool } else { accent };
        im.rect(c - 4, ty - 2, 8, 3, accent[2]);
        im.rect(c + 1, ty - 2, 3, 3, accent[1]);
        im.rect(c - 4, ty - 2, 5, 1, accent[3]);
        let x = if side { c - 5 - step as i32 } else { c - 4 };
        im.rect(x, ty + 1, 2, 6, accent[2]);
        im.set(x, ty + 6, accent[4])
    }
    if has("shawl") || has("capelet") {
        let r = if has("shawl") { ramp(0xdcd0c0) } else { ramp(if l.top == "robe" { 0x3a4a48 } else { 0x6a3438 }) };
        for y in 0..5 {
            let w = sh - 1 + y * 2 / 3 + (y > 0) as i32;
            let w2 = if side { 4 } else { w };
            for x in -w2..w2 {
                im.set(
                    c + x,
                    ty + y,
                    if x > w2 - 3 {
                        r[1]
                    } else if y == 4 {
                        if x % 2 == 0 {
                            r[1]
                        } else {
                            r[3]
                        }
                    } else if y == 0 {
                        r[3]
                    } else if (x + 20) % 4 == 0 {
                        mix(r[1], r[2], 0.5)
                    } else {
                        r[2]
                    },
                )
            }
        }
        if !back {
            im.set(fc, ty + 1, rgb(0xffe080))
        }
    }
    if !back {
        if has("stethoscope") {
            im.set(c - 2, ty + 1, rgb(0x3a4050));
            im.set(c - 2, ty + 2, rgb(0x3a4050));
            im.set(c - 1, ty + 3, rgb(0x3a4050));
            im.rect(c - 1, ty + 4, 2, 2, rgb(0xe8f0f8))
        }
        if has("bowtie") {
            let t = ramp(0x2f7a78);
            im.rect(fc - 3, ty, 2, 2, t[2]);
            im.rect(fc + 1, ty, 2, 2, t[1]);
            im.rect(fc - 1, ty, 2, 1, t[3])
        }
        if has("medal") {
            im.rect(c - 3, ty + 3, 1, 1, accent[2]);
            im.rect(c - 3, ty + 4, 2, 2, rgb(0xffd850))
        }
        if has("moon") || has("lanternpin") {
            im.rect(fc - 1, ty + 2, 2, 2, rgb(0xffe890))
        }
        if has("beads") {
            for x in [-2, 0, 2] {
                im.set(c + x, ty + 1 + (x == 0) as i32, rgb(if x == 0 { 0xe05048 } else { 0x50b8b0 }))
            }
        }
        if has("pearls") {
            for x in -2..2 {
                im.set(c + x, ty, rgb(if x % 2 == 0 { 0xffffff } else { 0xe0d8e8 }))
            }
        }
        if has("badge") {
            im.rect(c - 4, ty + 3, 2, 2, accent[2])
        }
    }
    if has("epaulettes") && !side {
        for x in [c - sh - 1, c + sh - 2] {
            im.rect(x, ty, 3, 2, rgb(0xf0c850));
            im.rect(x, ty + 1, 3, 1, rgb(0xb88828))
        }
    }

    let hd = head(
        l,
        dir,
        pose,
        hx,
        hy,
        if step {
            if f == 1 {
                1
            } else {
                -1
            }
        } else {
            0
        },
        blen,
    );
    im.blit(&hd, 0, 0);
    if pose == Pose::Bust {
        return im;
    }
    im.outline();
    if has("veil") {
        // sheer cloth, hung from the brim after the ink so the face shows through
        for y in hy + 4..ny {
            let w = 9;
            for x in hx - w..hx + w {
                let edge = x == hx - w || x == hx + w - 1;
                let net = (x + y) % 4 == 0 || (x - y).rem_euclid(4) == 0;
                let c = rgb(0xfff8e4);
                if im.on(x, y) {
                    let k = if edge {
                        0.6
                    } else if y == ny - 1 {
                        0.45
                    } else if net {
                        0.24
                    } else {
                        0.1
                    };
                    im.set(x, y, mix(im.get(x, y), c, k))
                } else if edge {
                    im.set(x, y, mix(c, rgb(0x8a8468), if edge { 0.35 } else { 0.1 }))
                }
            }
        }
    }
    im
}

/// Just the head, centred, for lists and badges.
pub fn face(l: &Look) -> Img {
    sprite(l, Dir::Down, Pose::Walk(0)).crop(5, body(&l.build).0 - 8, 22, 22)
}

fn wings(im: &mut Img, ty: i32, side: bool) {
    let c = [rgb(0xf8f4e8), rgb(0xdce0c4), rgb(0xffd878)];
    let y = ty as f32;
    for s in if side { vec![-1.0f32] } else { vec![-1.0, 1.0] } {
        // a tall forewing and a rounder hindwing, each with a rim, veins and an eye spot
        let wing = |im: &mut Img, p: &[(f32, f32)], c: u32, rim: u32| {
            let mut w = Img::new(CW, CH);
            w.blob(p, c);
            for y in 0..CH {
                for x in 0..CW {
                    if w.on(x, y) && (!w.on(x + s as i32, y) || !w.on(x, y - 1) || !w.on(x, y + 1)) {
                        w.set(x, y, rim)
                    }
                }
            }
            im.blit(&w, 0, 0)
        };
        wing(
            im,
            &[
                (16.0 + s * 3.0, y + 5.0),
                (16.0 + s * 10.0, y + 3.0),
                (16.0 + s * 12.5, y + 9.0),
                (16.0 + s * 9.0, y + 15.0),
                (16.0 + s * 5.0, y + 11.0),
            ],
            c[1],
            rgb(0xa4ac88),
        );
        wing(
            im,
            &[
                (16.0 + s * 3.0, y + 4.0),
                (16.0 + s * 7.0, y - 5.0),
                (16.0 + s * 12.5, y - 9.0),
                (16.0 + s * 13.5, y - 2.0),
                (16.0 + s * 10.0, y + 4.0),
            ],
            c[0],
            rgb(0xc0c4a0),
        );
        let e = |im: &mut Img, x: f32, y: f32| {
            let (x, y) = (x as i32, y as i32);
            im.rect(x, y, 3, 3, rgb(0xc08c50));
            im.set(x + 1, y + 1, c[2])
        };
        e(im, 15.0 + s * 10.5, y - 5.0);
        e(im, 15.0 + s * 9.0, y + 8.0);
    }
}

pub fn heart(im: &mut Img, x: i32, y: i32, c: u32) {
    let r = ramp(c);
    for (j, row) in [".##.##.", "#######", "#######", ".#####.", "..###..", "...#..."].iter().enumerate() {
        for (i, k) in row.chars().enumerate() {
            if k == '#' {
                im.set(x + i as i32, y + j as i32, if i > 4 || j > 3 { r[1] } else { r[2] })
            }
        }
    }
    im.set(x + 1, y + 1, r[4]);
}

pub use crate::bust::portrait;
