//! People: walking sprites (32x48) and three-quarter dialogue portraits (96x96).
//! Build, face shape, eye shape and signature garments all come from tags on `Look::acc`,
//! so each villager has their own silhouette rather than a recoloured template.
use crate::canvas::*;
use sim::data::Look;
use sim::Dir;
use std::f32::consts::{PI, TAU};

pub const CW: i32 = 32;
pub const CH: i32 = 48;
pub const PW: i32 = 96;
pub const PH: i32 = 96;

#[derive(Copy, Clone, PartialEq, Eq, Hash, Debug)]
pub enum Pose {
    Walk(u8),
    Swing(u8),
    Hold,
    Sit,
    Blink,
    /// Hands put somewhere, seated or not: left x, y and right x, y from the middle of the shoulders.
    Reach(bool, i8, i8, i8, i8),
    /// Standing with a blank face and no ink: what `bust` enlarges and paints on.
    Bust,
}

pub(crate) fn feminine(l: &Look) -> bool {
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
        _ => (11, 9, 5, 4, 4),
    }
}

/// Hair as two profiles across the 16 columns of the head, one hex digit per column:
/// `top` counts up from row 4 of the skull, `end` is the last row the hair covers.
fn cut(hs: &str, dir: Dir) -> (&'static str, &'static str) {
    const DOME: &str = "2456666666666542";
    const SIDE: &str = "245666666666542.";
    match dir {
        Dir::Up => (
            match hs {
                "crew" | "sidecut" => ".34555555555543.",
                "spiky" => "3576976986976853",
                "wild" => "3576776777677653",
                _ => DOME,
            },
            match hs {
                "crew" => ".79aaaaaaaaaa97.",
                "sidecut" => "89aabbbbbbbbaa98",
                "spiky" | "swept" | "short" => "8aabbabbbababba8",
                _ => "9abbbbbbbbbbbba9",
            },
        ),
        Dir::Down => match hs {
            "crew" => (".34555555555543.", ".643222222222346"),
            "spiky" => ("3576976986976853", "8865453543545688"),
            "swept" => ("2456778889989742", "8855545443443578"),
            "wild" => ("3576776777677653", "dd965545455459dd"),
            "sidecut" => ("2456666666666531", "9976554433322355"),
            "long" | "flow" => (DOME, "cc865432223568cc"),
            "wavy" => (DOME, "cb765543345567bc"),
            "bob" => (DOME, "bb955455554559bb"),
            "bun" => (DOME, "8864332222334688"),
            "locs" => (DOME, "bb843222222348bb"),
            "braid" => (DOME, "a975433222334579"),
            "ponytail" => (DOME, "9975554333455799"),
            "updo" | "messybun" => (DOME, "9965454554545699"),
            "crownbraid" => (DOME, "9965545445455699"),
            "pigtails" => (DOME, "8865554334555688"),
            "curly" | "afro" => (DOME, "9975454545454799"),
            _ => (DOME, "8954554345545598"),
        },
        _ => match hs {
            "crew" => (".3455555555542..", ".78875445322222."),
            "spiky" => ("365869768976852.", "8aaa98557454545."),
            "swept" => ("245666777889a8..", "8aaa98557454454."),
            "wild" => ("356767767776542.", "dddddcb97455455."),
            "sidecut" => ("245666666666542.", "8aa9866555545553"),
            "long" | "flow" | "locs" => (SIDE, "cccccba97433222."),
            "wavy" => (SIDE, "ccccccba8554334."),
            "bob" => (SIDE, "bbbbbbba8555555."),
            "bun" | "braid" => (SIDE, "8999988765433322"),
            "updo" | "messybun" | "crownbraid" => (SIDE, "8999988785455454"),
            "ponytail" | "pigtails" => (SIDE, "8999988785543334"),
            "curly" | "afro" => (SIDE, "9aaaa99785454545"),
            _ => (SIDE, "8aaa98557454545."),
        },
    }
}

/// Fill one hair cut into `h`; `hx` is the middle of the head, `hy` its crown.
fn comb(h: &mut Img, hs: &str, dir: Dir, hx: i32, hy: i32, col: u32) {
    let (t, e) = cut(hs, dir);
    let v = |s: &str, i: usize| s.as_bytes().get(i).and_then(|c| (*c as char).to_digit(16)).map(|d| d as i32);
    for i in 0..16 {
        if let (Some(t), Some(e)) = (v(t, i), v(e, i)) {
            h.rect(hx - 8 + i as i32, hy + 4 - t, 1, e - (4 - t) + 1, col)
        }
    }
}

/// Hair that falls past the shoulders, down to `len` rows below the crown.
fn tresses(h: &mut Img, hs: &str, hx: i32, hy: i32, len: i32, side: bool, sw: i32) {
    for y in 6..len {
        let w = match hs {
            "wild" => [0, 1, 2, 2, 1][(y / 2 % 5) as usize],
            "flow" => (y - 5) / 6,
            "wavy" => [0, 1, 1, 0][(y / 2 % 4) as usize],
            "locs" => 0,
            _ => 0,
        };
        let end = (y >= len - 2) as i32 + (y == len - 1) as i32 * 2;
        let s = if y > 13 { sw } else { 0 };
        let (a, b) = if side { (hx - 9 - w + end - s.abs(), hx - 1 - end) } else { (hx - 8 - w + end + s, hx + 8 + w - end + s) };
        for x in a..b {
            if hs == "locs" && (x - a) % 3 == 2 && y > 12 {
                continue;
            }
            if y == len - 1 && x % 3 == 0 {
                continue;
            }
            h.set(x, y + hy, 0xffff_ffff)
        }
    }
}

/// Light the flat hair shape: a soft band over the crown, strands between the locks, shade on the right.
fn strands(h: &mut Img, col: u32, hx: i32, hy: i32, soft: bool) {
    let r = ramp(col);
    let base = rgb(col);
    // on near-black hair the strands catch light instead of holding shade
    let dark = (base >> 16 & 255) + (base >> 8 & 255) + (base & 255) < 0xa0;
    let groove = if dark { mix(base, r[3], 0.45) } else { r[1] };
    let s = h.clone();
    for y in 0..h.h {
        for x in 0..h.w {
            if s.get(x, y) != base {
                continue;
            }
            let (dx, dy) = (x - hx, y - hy);
            let top = (0..5).take_while(|k| s.on(x, y - k)).count() as i32;
            let c = if soft {
                let (u, v) = ((x + (y / 3) % 2 * 2) % 4, y % 3);
                if !s.on(x, y + 1) || !s.on(x + 1, y) || v == 2 && u < 3 || u == 3 && v == 1 {
                    r[1]
                } else if v == 0 && u == 1 && dx < 4 {
                    mix(r[2], r[3], if dy < 4 { 1.0 } else { 0.5 })
                } else if dx > 6 {
                    mix(r[1], base, 0.5)
                } else {
                    base
                }
            } else if !s.on(x, y + 1) || !s.on(x + 1, y) {
                r[1]
            } else if (2..=3).contains(&top) && dy < 4 && (-6..2).contains(&dx) {
                if dx == -2 {
                    base
                } else if top == 2 && (-5..-2).contains(&dx) {
                    mix(r[3], r[4], 0.5)
                } else {
                    r[3]
                }
            } else if dy > 2 && (dx * 7 + 70) % 3 == 0 {
                groove
            } else if dx > 5 || dy > 8 && dx > 2 {
                r[1]
            } else {
                base
            };
            h.set(x, y, c);
        }
    }
}

/// One character frame. `Dir::Left` is produced by mirroring `Dir::Right`.
pub fn sprite(l: &Look, dir: Dir, pose: Pose) -> Img {
    if dir == Dir::Left {
        return sprite(l, Dir::Right, pose).flip();
    }
    let mut im = Img::new(CW, CH);
    let has = |s: &str| l.has(s);
    let (h0, th, sh, wa, hip) = body(&l.build);
    let child = l.build == "child";
    let (side, back) = (dir == Dir::Right, dir == Dir::Up);
    let walking = matches!(pose, Pose::Walk(_));
    let f = if let Pose::Walk(f) = pose { f % 4 } else { 0 };
    let step = walking && f % 2 == 1;
    let bob = if step { -1 } else { 0 };
    let c = 16;
    let sit = matches!(pose, Pose::Sit | Pose::Reach(true, ..));
    let busy = matches!(pose, Pose::Swing(_) | Pose::Hold | Pose::Reach(..));
    // seated, the body comes down until the legs fold
    let drop =
        if sit { (CH - 3 - (h0 + 12 + if child { 1 } else { 2 } + th) - if child { 5 } else { 7 }).clamp(0, 7) } else { 0 };
    let hy = h0 + bob + drop; // crown of the skull
    let hh = 12;
    let ny = hy + hh; // neck
    let ty = ny + if child { 1 } else { 2 }; // shoulders
    let gy = CH - 3;
    let ly = ty + th;
    let lean = (l.build == "elder" && side) as i32;
    let (skin, top, bot, und) = (ramp(l.skin), ramp(l.topcol), ramp(l.bottom), ramp(l.under));
    let shoe = ramp(if has("tallboots") {
        0x7a4a2c
    } else if l.bottom == 0x2a2a34 {
        0x6a4a34
    } else {
        0x54382c
    });
    let accent = ramp(0xd84c48);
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
    let blen = match hs {
        "long" | "flow" => 21,
        "wild" => 19,
        "wavy" => 14,
        "locs" => 16,
        "bob" => 12,
        "curly" => 11,
        _ => 0,
    };
    if !back && blen > 11 {
        let mut h = Img::new(CW, CH);
        tresses(&mut h, hs, if side { c + 1 } else { c }, hy, blen, side, step as i32 * if f == 1 { 1 } else { -1 });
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
    let boot = if has("tallboots") { 5 } else { 2 };
    let leg = |im: &mut Img, x: i32, off: i32, lift: i32, dark: bool, w: i32| {
        for y in ly..gy - lift {
            let t = (y - ly) as f32 / (gy - ly) as f32;
            let xx = x + (off as f32 * t).round() as i32;
            let sho = y >= gy - lift - boot;
            let r = if sho { &shoe } else { &bot };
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
            im.rect(c + 3, ly + 4, 3, (gy - ly - 6).max(0), bot[1]);
            im.rect(c + 3, gy - 2, 4, 1, shoe[2]);
            im.rect(c + 3, gy - 1, 5, 1, shoe[0])
        } else {
            for x in [c - 1 - w, c + 1] {
                im.rect(x, ly, w, 3, bot[3]);
                im.rect(x + w - 1, ly, 1, 3, bot[2]);
                im.rect(x, ly + 3, w, (gy - ly - 5).max(0), bot[1]);
                im.rect(x, gy - 2, w, 1, shoe[2]);
                im.rect(x, gy - 1, w, 1, shoe[0])
            }
            im.rect(c - 1, ly, 2, 3, bot[1])
        }
    } else if side {
        let (a, b) = if walking { [(0, 0), (5, -5), (0, 0), (-5, 5)][f as usize] } else { (0, 0) };
        leg(&mut im, c - 2, b, (b < 0) as i32, true, 4);
        leg(&mut im, c - 2, a, (a < 0) as i32, false, 4)
    } else {
        let w = if hip > 4 { 4 } else { 3 };
        let (a, b) = if walking { [(0, 0), (2, 0), (0, 0), (0, 2)][f as usize] } else { (0, 0) };
        leg(&mut im, c - 1 - w, 0, a, false, w);
        leg(&mut im, c + 1, 0, b, false, w);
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
            (d + lean, d - (l.build == "stout" && t < 0.3) as i32)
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
        let hem = gy - if l.top == "robe" { 1 } else { 4 };
        for y in ly - 2..hem {
            let k = (y - ly + 2) * 3 / 10;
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
                if p == top[2] || p == top[1] {
                    if y % 4 == 1 || (x + 20) % 4 == 1 {
                        im.set(
                            c + x,
                            ty + y,
                            if y % 4 == 1 && (x + 20) % 4 == 1 { rgb(0xf0c898) } else { mix(p, rgb(0x3a1c2c), 0.5) },
                        )
                    }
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
    if has("wings") && back {
        wings(&mut im, ty, false)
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
    let wide = matches!(l.build.as_str(), "broad" | "stout" | "stocky") as i32;
    let slv = match l.top.as_str() {
        "vest" | "overalls" | "apron" => &und,
        _ => &top,
    };
    let arm = |im: &mut Img, x0: f32, y0: f32, x1: f32, y1: f32, dark: bool| {
        for i in 0..=9 {
            let t = i as f32 / 9.0;
            let (x, y) = ((x0 + (x1 - x0) * t).round() as i32, (y0 + (y1 - y0) * t).round() as i32);
            let r = if t > cut { &skin } else { slv };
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
        Pose::Reach(_, lx, ly, rx, ry) => {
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
                im.rect(c + 10, ty - 11, 2, 3, skin[2])
            } else {
                arm(&mut im, xl, ya, c as f32 - 11.0, ya - 8.0, false);
                arm(&mut im, xr, ya, c as f32 + 9.0, ya - 8.0, true);
                for x in [c - 10, c + 8] {
                    im.rect(x, ty - 11, 2, 4, skin[2])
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
    let hx = c + lean * 2 + side as i32;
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
    if has("scarf") {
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

/// The head on its own layer: skull, face, hair and whatever is worn on it.
fn head(l: &Look, dir: Dir, pose: Pose, hx: i32, hy: i32, sw: i32, blen: i32) -> Img {
    let has = |s: &str| l.has(s);
    let (side, back) = (dir == Dir::Right, dir == Dir::Up);
    let child = l.build == "child";
    let hs = l.hair.as_str();
    let skin = ramp(l.skin);
    let accent = ramp(0xd84c48);
    let r = ramp(l.haircol);
    let hair = rgb(l.haircol);
    let mut hd = Img::new(CW, CH);
    let square = has("square");
    // skull: rows from the crown, inset each side
    for y in 0..12 {
        let i = match y {
            0 => 4,
            1 => 2,
            2 => 1,
            3..=8 => 0,
            9 => !square as i32,
            10 => {
                if square {
                    1
                } else {
                    2
                }
            }
            _ => {
                if square {
                    3
                } else {
                    4
                }
            }
        };
        let (a, b) = if side { (-7 + i, 7 - if y > 9 { i - 1 } else { i }) } else { (-7 + i, 7 - i) };
        for x in a..b {
            hd.set(
                hx + x,
                hy + y,
                if x == b - 1 || y == 11 && x > 0 {
                    skin[1]
                } else if x <= a + 1 && (3..9).contains(&y) && !side {
                    skin[3]
                } else {
                    skin[2]
                },
            )
        }
    }
    if !back {
        let ey = hy + 6;
        let ink = mix(rgb(0x2a1a28), skin[0], 0.12);
        let sleepy = has("sleepy") || has("droop");
        let keen = has("keen");
        let fem = feminine(l);
        let blush = mix(
            skin[2],
            rgb(0xe85a5c),
            if has("rosy") || has("sunburn") {
                0.5
            } else if fem || child {
                0.34
            } else {
                0.16
            },
        );
        let dark = (skin[2] >> 8 & 255) < 0x70;
        let (iris, deep) = (mix(rgb(l.eye), 0xffff_ffff, if dark { 0.3 } else { 0.08 }), mix(rgb(l.eye), ink, 0.8));
        // `o` points away from the nose
        let eye = |hd: &mut Img, x: i32, o: i32| {
            if pose == Pose::Blink {
                hd.rect(x, ey + 2, 2, 1, ink);
                return;
            }
            // lash, pupil, and light pooling at the bottom of the iris; a glint of white on the outer side
            let w = mix(0xffff_ffff, skin[3], 0.18);
            let out = if o < 0 { x - 1 } else { x + 2 };
            hd.rect(x, ey, 2, 1, ink);
            hd.rect(x, ey + 1, 2, 1, deep);
            hd.rect(x, ey + 2, 2, 1, iris);
            hd.set(out, ey + 1, w);
            if !sleepy {
                hd.set(out, ey + 2, mix(w, skin[2], 0.4))
            }
            if fem || keen {
                hd.set(out, ey - keen as i32 * (!fem) as i32, ink)
            }
            if sleepy {
                hd.rect(x, ey - 1, 2, 1, skin[1]);
                hd.set(out, ey + 1, skin[1])
            }
            if dark {
                hd.set(out, ey + 1, 0xffff_ffff);
                hd.set(out, ey + 2, w)
            }
            if has("roundeyes") {
                hd.rect(x, ey - 1, 2, 1, ink);
                hd.rect(x, ey, 2, 1, deep);
                hd.set(out, ey, w)
            }
        };
        let brow = if hs == "bald" {
            rgb(0xb8b0ac)
        } else if hs == "balding" {
            r[2]
        } else {
            r[1]
        };
        let thick = has("thickbrow") || matches!(hs, "bald" | "balding");
        let plain = pose == Pose::Bust;
        if plain {
        } else if side {
            hd.set(hx + 7, hy + 8, skin[2]);
            if has("bignose") {
                hd.set(hx + 7, hy + 7, skin[2])
            }
            hd.set(hx + 6, hy + 9, skin[1]);
            hd.rect(hx + 1, hy + 9, 2, 1, blush);
            eye(&mut hd, hx + 3, if fem { -1 } else { 1 });
            let lip = mix(skin[0], rgb(0xb04048), 0.45);
            if has("grin") {
                hd.rect(hx + 3, hy + 10, 3, 1, 0xffff_ffff);
                hd.set(hx + 2, hy + 9, lip);
                hd.rect(hx + 3, hy + 11, 2, 1, lip)
            } else {
                hd.rect(hx + 4, hy + 10, 2, 1, lip);
                if has("smirk") || has("soft") {
                    hd.set(hx + 3, hy + 9, mix(lip, skin[2], 0.35))
                }
                if has("stern") {
                    hd.set(hx + 3, hy + 10, lip);
                    hd.rect(hx + 3, ey - 2, 2, 1, brow);
                    hd.set(hx + 5, ey - 1, brow)
                }
            }
            if thick {
                hd.rect(hx + 3, ey - 2, 3, 1, brow)
            }
        } else {
            eye(&mut hd, hx - 4, -1);
            eye(&mut hd, hx + 2, 1);
            hd.rect(hx - 6, hy + 9, 2, 1, blush);
            hd.rect(hx + 4, hy + 9, 2, 1, blush);
            hd.set(hx, hy + 8, skin[1]);
            if has("bignose") {
                hd.rect(hx - 1, hy + 8, 2, 1, skin[1]);
                hd.set(hx - 1, hy + 7, skin[3])
            }
            // the mouth wears the same resting expression as the portrait
            let lip = mix(skin[0], rgb(0xb04048), if fem { 0.6 } else { 0.35 });
            let faint = mix(lip, skin[2], 0.45);
            if has("grin") {
                hd.rect(hx - 2, hy + 10, 4, 1, lip);
                hd.rect(hx - 1, hy + 10, 2, 1, 0xffff_ffff);
                hd.rect(hx - 1, hy + 11, 2, 1, lip)
            } else if has("shy") {
                hd.set(hx - 1, hy + 10, lip);
                hd.set(hx, hy + 10, faint)
            } else {
                hd.rect(hx - 1, hy + 10, 2, 1, lip);
                if has("smirk") {
                    hd.set(hx + 1, hy + 9, mix(lip, skin[2], 0.2))
                }
                if has("soft") {
                    hd.set(hx - 2, hy + 9, faint);
                    hd.set(hx + 1, hy + 9, faint)
                }
                if has("stern") {
                    hd.set(hx - 2, hy + 10, lip);
                    hd.set(hx + 1, hy + 10, lip)
                }
                if has("wistful") {
                    hd.set(hx - 2, hy + 11, faint);
                    hd.set(hx + 1, hy + 11, faint)
                }
            }
            if !thick {
                let b = mix(brow, skin[2], 0.45);
                let up = has("smirk") as i32;
                hd.rect(hx - 5, ey - 2, 2, 1, b);
                hd.rect(hx + 3, ey - 2 - up, 2, 1, b)
            }
            if has("stern") {
                hd.set(hx - 3, ey - 1, brow);
                hd.set(hx + 2, ey - 1, brow)
            }
            if has("gaptooth") {
                hd.set(hx, hy + 10, lip)
            }
            if thick {
                hd.rect(hx - 5, ey - 2, 3, 1, brow);
                hd.rect(hx + 2, ey - 2, 3, 1, brow);
                hd.set(hx - 5, ey - 1, mix(brow, skin[2], 0.5));
                hd.set(hx + 4, ey - 1, mix(brow, skin[2], 0.5))
            }
            if has("freckles") {
                for (x, y) in [(-3, 8), (2, 8), (-4, 9), (3, 9)] {
                    hd.set(hx + x, hy + y, mix(skin[2], skin[1], 0.8))
                }
            }
            if has("wrinkles") {
                hd.set(hx - 3, hy + 10, skin[1]);
                hd.set(hx + 2, hy + 10, skin[1])
            }
        }
        // ears, where the hair leaves them showing
        if side {
            hd.rect(hx - 2, hy + 6, 2, 3, skin[2]);
            hd.set(hx - 1, hy + 7, skin[1]);
            hd.set(hx - 2, hy + 8, skin[1])
        } else {
            hd.rect(hx - 8, hy + 6, 1, 3, skin[2]);
            hd.rect(hx + 7, hy + 6, 1, 3, skin[1])
        }
        if !plain && has("scar") {
            hd.set(hx + 5, hy + 4, skin[4]);
            hd.set(hx + 5, hy + 9, skin[4])
        }
        if !plain && has("bandaid") {
            hd.rect(hx + if side { 5 } else { -1 }, hy + 8, 3, 1, rgb(0xf8e4bc))
        }
        if !plain && has("tattoo") {
            hd.set(hx + 1, hy + 12, rgb(0x3a6078));
            hd.set(hx + 2, hy + 11, rgb(0x3a6078))
        }
        if !plain && has("stubble") {
            for y in 9..12 {
                for x in -7..7 {
                    let p = hd.get(hx + x, hy + y);
                    if (p == skin[2] || p == skin[3] || p == skin[1]) && (y > 9 || !(-4..4).contains(&x)) && (!side || x > -2) {
                        hd.set(hx + x, hy + y, mix(p, r[1], 0.3))
                    }
                }
            }
        }
        if !plain && has("soot") {
            hd.rect(hx + if side { 1 } else { -6 }, hy + 9, 2, 1, mix(skin[1], ink, 0.4));
            hd.set(hx + 2, hy + 4, mix(skin[1], ink, 0.3))
        }
        if has("beard") || has("longbeard") {
            let last = if has("longbeard") { 18 } else { 13 };
            for y in 7..=last {
                let w = match y {
                    7 | 8 => 7,
                    9 => 7,
                    10 => 7,
                    11 => 6,
                    12 => 5,
                    13 => {
                        if last > 13 {
                            5
                        } else {
                            3
                        }
                    }
                    14 | 15 => 4,
                    16 => 3,
                    17 => 2,
                    _ => 1,
                };
                let (a, b) = if side {
                    (
                        if y < 10 {
                            -1
                        } else if y < 12 {
                            0
                        } else {
                            2 - (last > 13) as i32
                        },
                        if y < 9 { 1 } else { (w + 1).min(7) },
                    )
                } else {
                    (-w, w)
                };
                for x in a..b {
                    if !side && (y < 9 && x.abs() < 6 && x != -7 || y == 9 && (x < -2 || x > 1) && (-5..5).contains(&x)) {
                        continue;
                    }
                    if side && y == 9 && (1..3).contains(&x) {
                        continue;
                    }
                    hd.set(
                        hx + x,
                        hy + y,
                        if y == last || x == b - 1 || x > 3 {
                            r[1]
                        } else if (x + y / 3 + 21) % 3 == 0 && y > 10 {
                            mix(r[1], r[2], 0.5)
                        } else if x < -2 && y < 12 {
                            mix(r[2], r[3], 0.5)
                        } else {
                            r[2]
                        },
                    );
                }
            }
            if side {
                hd.rect(hx + 5, hy + 10, 2, 1, mix(skin[0], r[0], 0.5))
            } else {
                hd.rect(hx - 1, hy + 10, 2, 1, mix(skin[1], r[0], 0.4));
                hd.set(hx - 3, hy + 10, r[1]);
                hd.set(hx + 2, hy + 10, r[1])
            }
        }
        if !plain && has("mustache") {
            let r = if hs == "balding" { ramp(0xf0f0f4) } else { r };
            if side {
                hd.rect(hx + 3, hy + 9, 4, 1, r[2]);
                hd.set(hx + 2, hy + 8, r[2])
            } else {
                hd.rect(hx - 4, hy + 9, 8, 1, r[2]);
                hd.set(hx - 5, hy + 8, r[3]);
                hd.set(hx + 4, hy + 8, r[2]);
                hd.set(hx - 1, hy + 9, r[1]);
                hd.set(hx, hy + 9, r[1])
            }
        }
        if !plain && has("glasses") {
            let g = rgb(0x5a382c);
            let lens = |hd: &mut Img, x: i32| {
                for k in 0..4 {
                    hd.set(x + k, ey - 1, g);
                    hd.set(x + k, ey + 3, g)
                }
                for k in 0..3 {
                    for x in [x - 1, x + 4] {
                        hd.set(x, ey + k, g)
                    }
                    for x in [x, x + 3] {
                        let p = hd.get(x, ey + k);
                        if p == skin[2] || p == skin[3] || p == skin[1] {
                            hd.set(x, ey + k, mix(p, 0xffff_ffff, 0.45))
                        }
                    }
                }
            };
            if side {
                lens(&mut hd, hx + 2);
                hd.rect(hx - 2, ey, 3, 1, g)
            } else {
                lens(&mut hd, hx - 5);
                lens(&mut hd, hx + 1);
                hd.rect(hx - 7, ey, 1, 1, g);
                hd.rect(hx + 6, ey, 1, 1, g)
            }
        }
        if !plain && has("monocle") {
            let x = hx + if side { 2 } else { 1 };
            let g = rgb(0xe8b83c);
            for k in 0..4 {
                hd.set(x + k, ey - 1, g);
                hd.set(x + k, ey + 3, g)
            }
            for k in 0..3 {
                hd.set(x - 1, ey + k, g);
                hd.set(x + 4, ey + k, g)
            }
            for (a, b) in [(4, 4), (5, 6), (5, 8)] {
                hd.set(x + a, ey + b, mix(g, ink, 0.25))
            }
        }
        if !plain && has("eyepatch") {
            let x = hx + if side { 3 } else { 2 };
            hd.rect(x, ey, 3, 3, ink);
            hd.set(x, ey, rgb(0x4a4054));
            let k = mix(ink, skin[1], 0.35);
            if side {
                hd.line(hx - 4, ey - 1, x, ey, k)
            } else {
                hd.line(hx - 6, ey - 2, x, ey - 1, k);
                hd.line(x + 3, ey, hx + 6, ey, k)
            }
        }
        if !plain && has("wheat") {
            hd.line(hx + 1, hy + 10, hx + 5, hy + 10, rgb(0xd8b048));
            hd.line(hx + 6, hy + 9, hx + 9, hy + 8, rgb(0xf4dc80))
        }
        if !plain && has("pipe") {
            let o = side as i32 * 4;
            hd.rect(hx + 1 + o, hy + 10, 3, 1, rgb(0x4a2c24));
            hd.set(hx + 5, hy + 9, skin[2]);
            hd.rect(hx + 4 + o, hy + 10, 3, 3, rgb(0x9a6040));
            hd.rect(hx + 4 + o, hy + 10, 3, 1, rgb(0x3a2420));
            hd.rect(hx + 6 + o, hy + 11, 1, 2, rgb(0x74442e))
        }
        if !plain && has("flour") {
            hd.rect(hx - if side { -1 } else { 6 }, hy + 9, 2, 1, mix(skin[3], 0xffff_ffff, 0.8))
        }
        if hs == "flow" && l.top == "robe" && !side {
            hd.set(hx, hy + 4, rgb(0xffd860));
            hd.set(hx, hy + 5, rgb(0xffd860))
        }
    }

    // ---- hair ----
    let mut h = Img::new(CW, CH);
    let hatted = l.acc.iter().any(|a| a.starts_with("hat_")) || has("turban") || has("kerchief");
    let soft = matches!(hs, "curly" | "afro");
    if !matches!(hs, "bald" | "balding" | "mohawk") {
        if back && blen > 11 {
            let mut t = Img::new(CW, CH);
            tresses(&mut t, hs, hx, hy, blen, false, sw);
            for y in 0..CH {
                for x in 0..CW {
                    if t.on(x, y) {
                        h.set(x, y, hair)
                    }
                }
            }
        }
        comb(&mut h, hs, dir, hx, hy, hair);
        let (bx, by) = if side { (hx - 5, hy - 3) } else { (hx, hy - 4) };
        match hs {
            "bun" => h.ell(bx as f32, by as f32 + 0.5, 3.6, 2.8, hair),
            "messybun" => {
                h.ell(bx as f32, by as f32 + 0.5, 4.0, 3.0, hair);
                h.set(bx - 4, by - 2, hair);
                h.set(bx + 3, by - 3, hair)
            }
            "updo" => h.ell(bx as f32, by as f32 + 0.5, 4.8, 3.2, hair),
            "locs" => h.ell(bx as f32, by as f32 + 1.0, 4.4, 2.6, hair),
            "ponytail" => {
                if side {
                    for k in 0..14 {
                        let o = [0, 1, 2, 2, 3, 3, 3, 3, 3, 3, 2, 2, 1, 1][k as usize];
                        let w = if k > 11 { 2 } else { 4 };
                        h.rect(hx - 9 - o + if k > 6 { -sw.abs() } else { 0 }, hy + 1 + k, w, 1, hair)
                    }
                } else if back {
                    for k in 0..15 {
                        h.rect(
                            hx - 2 + (k > 7) as i32 * sw - (k > 3 && k < 11) as i32,
                            hy + 3 + k,
                            4 + (k > 3 && k < 11) as i32 * 2 - (k > 13) as i32 * 2,
                            1,
                            hair,
                        )
                    }
                } else {
                    for k in 0..14 {
                        let o = [0, 1, 1, 2, 2, 2, 2, 2, 2, 1, 1, 1, 1, 1][k as usize];
                        h.rect(
                            hx + 7 + o - (k == 0) as i32 + (k > 6) as i32 * sw.max(0),
                            hy + 1 + k,
                            if k > 11 { 1 } else { 3 },
                            1,
                            hair,
                        )
                    }
                }
            }
            "pigtails" => {
                for s in if side { vec![-9] } else { vec![-10, 9] } {
                    let o = if side { -sw.abs() } else { sw };
                    h.ell((hx + s) as f32 + 0.5, hy as f32 + 7.0, 2.4, 3.6, hair);
                    h.ell((hx + s + o) as f32 + 0.5, hy as f32 + 9.0, 2.4, 3.6, hair);
                    h.rect(hx + s + o, hy + 12, 1, 2, hair)
                }
            }
            "curly" => {
                for i in 0..11 {
                    let a = PI * (0.96 + i as f32 / 10.0 * 1.08);
                    h.ell(hx as f32 - 0.5 - side as i32 as f32 + a.cos() * 8.0, hy as f32 + 5.0 + a.sin() * 7.0, 2.0, 2.0, hair)
                }
            }
            "afro" => {
                let (cx, cy) = (hx as f32 - side as i32 as f32 * 1.6 - 0.5, hy as f32 + 2.6);
                for i in 0..18 {
                    let a = TAU * i as f32 / 18.0;
                    if !back && a.sin() > 0.35 || side && a.cos() > 0.25 && a.sin() > -0.35 {
                        continue;
                    }
                    h.ell(cx + a.cos() * 7.6, cy + a.sin() * 6.4, 3.0, 3.0, hair)
                }
            }
            _ => {}
        }
    } else if hs == "balding" {
        if side {
            h.rect(hx - 7, hy + 4, 5, 5, hair);
            h.rect(hx - 6, hy + 3, 3, 1, hair);
            h.rect(hx - 6, hy + 9, 3, 1, hair)
        } else if back {
            h.rect(hx - 8, hy + 4, 16, 5, hair);
            h.rect(hx - 7, hy + 9, 14, 1, hair)
        } else {
            for x in [-8, 6] {
                h.rect(hx + x, hy + 3, 2, 5, hair)
            }
            h.set(hx - 8, hy + 8, hair);
            h.set(hx + 7, hy + 8, hair)
        }
    } else if hs == "mohawk" {
        if side {
            for x in -7..6 {
                let t = [1, 3, 4, 5, 5, 6, 6, 6, 5, 5, 4, 3, 2][(x + 7) as usize];
                h.rect(hx + x, hy + 2 - t, 1, t + 1, hair)
            }
            h.rect(hx - 8, hy + 1, 3, 8, hair)
        } else {
            h.rect(hx - 2, hy - 4, 4, if back { 14 } else { 8 }, hair);
            h.rect(hx - 1, hy - 5, 2, 1, hair)
        }
        for y in 1..6 {
            for x in -7..7 {
                let p = hd.get(hx + x, hy + y);
                if hd.on(hx + x, hy + y) && !h.on(hx + x, hy + y) && (back || !side && !(-5..5).contains(&x) || side && x < 0) {
                    hd.set(hx + x, hy + y, mix(p, hair, 0.5))
                }
            }
        }
    }
    if hatted {
        for y in 0..hy + 1 {
            for x in 0..CW {
                h.set(x, y, 0)
            }
        }
    }
    strands(&mut h, l.haircol, hx, hy, soft);
    match hs {
        "ponytail" => {
            let g = rgb(0xe8b83c);
            if side {
                h.rect(hx - 8, hy + 2, 1, 2, g)
            } else if back {
                h.rect(hx - 2, hy + 4, 4, 1, g)
            } else {
                h.rect(hx + 7, hy + 2, 1, 2, g)
            }
        }
        "pigtails" => {
            for s in if side { vec![-8] } else { vec![-9, 8] } {
                h.rect(hx + s, hy + 3, 1, 2, accent[3])
            }
        }
        "bun" | "messybun" | "updo" if !hatted => {
            let (bx, by) = if side { (hx - 5, hy - 3) } else { (hx, hy - 4) };
            for x in -2..3 {
                if h.on(bx + x, by + 3) {
                    h.set(bx + x, by + 3, r[1])
                }
            }
            h.rect(bx - 2, by - 1, 2, 1, r[3]);
            if hs == "messybun" {
                h.line(bx - 5, by - 2, bx + 4, by + 2, rgb(0xe8c050));
                h.set(bx - 5, by - 2, rgb(0xf0a0a0))
            }
        }
        "braid" => {
            let (x, y) = if back {
                (hx - 2, hy + 9)
            } else if side {
                (hx - 7, hy + 9)
            } else {
                (hx + 5, hy + 9)
            };
            let n = if back { 5 } else { 4 };
            let x0 = x;
            let swing = if side { -sw.abs() } else { sw };
            for k in 0..n {
                let o = k % 2;
                let x = x0 + (k > 1) as i32 * swing;
                h.rect(x, y + k * 3, 4, 2, r[2]);
                h.set(x + 3 * (1 - o), y + k * 3, r[1]);
                h.set(x + 3 * o, y + k * 3 + 1, r[1]);
                h.set(x + o + 1, y + k * 3, r[3]);
                h.rect(x + 1, y + k * 3 + 2, 2, 1, r[1])
            }
            let x = x0 + swing;
            h.rect(x + 1, y + n * 3 - 1, 2, 1, accent[3]);
            h.rect(x + 1, y + n * 3, 2, 2, r[1])
        }
        "crownbraid" => {
            for x in -7..7i32 {
                let y = [3, 1, 0, -1, -1, -2, -2, -2, -2, -1, -1, 0, 1, 3][(x + 7) as usize];
                let x = hx + x - side as i32;
                let k = (x + 40) % 3;
                h.set(x, hy + y - 1, if k == 0 { r[1] } else { r[3] });
                h.set(x, hy + y, if k == 1 { r[1] } else { r[3] });
                h.set(x, hy + y + 1, r[1])
            }
        }
        "locs" => {
            for y in hy + 11..hy + blen {
                if (y - hy) % 5 == 3 {
                    for x in 0..CW {
                        if h.on(x, y) && x % 3 != 2 {
                            h.set(x, y, rgb(0xe8b83c))
                        }
                    }
                }
            }
        }
        _ => {}
    }
    if has("streak") {
        let c = rgb(if l.haircol == 0x3a2a5e { 0xb8a0f0 } else { 0xf4ecec });
        for y in 0..CH {
            let dy = y - hy;
            let x = if back {
                continue;
            } else if side {
                hx - 1 - (dy - 1).max(0) / 4
            } else {
                hx - 4 - (dy - 1).clamp(0, 3)
            };
            if dy < 14 && h.on(x, y) {
                h.set(x, y, c);
                if dy < 5 && h.on(x + 1, y) {
                    h.set(x + 1, y, mix(c, r[2], 0.35))
                }
            }
        }
    }
    // the fringe throws a little shade on the brow
    if !back {
        for y in hy + 1..hy + 7 {
            for x in hx - 6..hx + 6 {
                if h.on(x, y) && !h.on(x, y + 1) {
                    let q = hd.get(x, y + 1);
                    if q == skin[2] || q == skin[3] {
                        hd.set(x, y + 1, mix(skin[1], skin[2], 0.35))
                    }
                }
            }
        }
    }
    hd.blit(&h, 0, 0);
    if has("earrings") && !back {
        let g = rgb(0xffd050);
        if side {
            hd.rect(hx - 1, hy + 9, 1, 2, g)
        } else {
            hd.rect(hx - 8, hy + 9, 1, 2, g);
            hd.rect(hx + 7, hy + 9, 1, 2, g)
        }
    }

    // ---- headwear ----
    // a crown of `tall` rows and half width `w` over a curved brim
    let brimmed = |hd: &mut Img, col: u32, brim: i32, tall: i32, w: i32, band: u32| {
        let r = ramp(col);
        let b = ramp(band);
        for y in 0..tall {
            let i = (y == 0) as i32 * if tall > 6 { 0 } else { 2 } + (y == 1 && tall <= 6) as i32;
            for x in -w + i..w - i {
                let k = if x > w - 3 {
                    1
                } else if x < -w + 2 + i {
                    3
                } else {
                    2
                };
                hd.set(
                    hx + x,
                    hy + 1 - tall + y,
                    if y >= tall - 2 {
                        b[k]
                    } else if y == 0 && tall > 6 {
                        r[3]
                    } else {
                        r[k]
                    },
                )
            }
        }
        for x in -brim..brim {
            let e = x < -brim + 2 || x >= brim - 2;
            if !e {
                hd.set(hx + x, hy + 1, r[3]);
                hd.set(hx + x, hy + 2, r[2])
            }
            hd.set(hx + x, if e { hy + 1 } else { hy + 3 }, r[1]);
            if x == -brim + 1 || x == brim - 2 {
                hd.set(hx + x, hy + 2, r[1])
            }
        }
    };
    if has("hat_straw") {
        brimmed(&mut hd, 0xe4c064, 11, 5, 6, 0xb84c40);
        for x in (hx - 8..hx + 9).step_by(3) {
            hd.set(x, hy + 2, rgb(0xc09a48))
        }
    }
    if has("hat_top") {
        brimmed(&mut hd, 0x443a54, 9, 9, 6, 0xb04450)
    }
    if has("hat_flat") {
        // a soft tweed cap with a short peak
        let r = ramp(0x7a6a50);
        for y in -4..3 {
            let i = match y {
                -4 => 4,
                -3 => 2,
                -2 => 1,
                _ => 0,
            };
            for x in -8 + i..8 - i {
                let k = if x > 3 {
                    1
                } else if x < -5 || y == -4 {
                    3
                } else {
                    2
                };
                hd.set(
                    hx + x,
                    hy + y,
                    if (x + y).rem_euclid(4) == 0 && (x - y).rem_euclid(3) == 0 { mix(r[k], r[0], 0.4) } else { r[k] },
                )
            }
        }
        hd.rect(hx - 1, hy - 5, 2, 1, r[1]);
        if side {
            hd.rect(hx + 3, hy + 2, 8, 1, r[1]);
            hd.rect(hx + 3, hy + 3, 7, 1, r[0])
        } else if !back {
            hd.rect(hx - 6, hy + 2, 12, 1, r[3]);
            hd.rect(hx - 6, hy + 3, 12, 1, r[1])
        }
    }
    if has("hat_captain") {
        let r = ramp(0xf4f2ee);
        hd.rect(hx - 7, hy - 5, 14, 1, r[3]);
        hd.rect(hx - 9, hy - 4, 18, 3, r[2]);
        hd.rect(hx + 4, hy - 4, 5, 3, r[1]);
        hd.rect(hx - 8, hy - 1, 16, 1, r[1]);
        let n = ramp(0x2f4a6f);
        hd.rect(hx - 8, hy, 16, 2, n[2]);
        hd.rect(hx + 4, hy, 4, 2, n[1]);
        hd.rect(hx - 8, hy + 1, 16, 1, rgb(0xd8a840));
        if !back {
            let o = if side { 3 } else { 0 };
            hd.rect(hx - 6 + o, hy + 2, 12, 1, rgb(0x1e2438));
            hd.rect(hx - 5 + o, hy + 3, 10, 1, rgb(0x2c3450));
            hd.rect(hx - 1 + o, hy - 3, 2, 3, rgb(0xf0bc40));
            hd.set(hx - 1 + o, hy - 1, rgb(0xa87820))
        }
    }
    if has("hat_chef") {
        let r = ramp(0xf6f4f2);
        hd.ell(hx as f32 - 5.0, hy as f32 - 5.0, 4.0, 3.4, r[2]);
        hd.ell(hx as f32 + 4.0, hy as f32 - 5.0, 4.0, 3.4, r[1]);
        hd.ell(hx as f32 - 0.5, hy as f32 - 6.0, 4.6, 3.6, r[2]);
        hd.rect(hx - 6, hy - 4, 11, 4, r[2]);
        for x in [-3, 1] {
            hd.rect(hx + x, hy - 5, 1, 4, r[1])
        }
        hd.rect(hx - 7, hy - 1, 14, 3, r[2]);
        hd.rect(hx + 4, hy - 1, 3, 3, r[1]);
        hd.rect(hx - 7, hy + 2, 14, 1, r[1])
    }
    if has("hat_wizard") {
        let r = ramp(0x3a5c5a);
        for y in 0..10 {
            let w = 1 + y * 7 / 10;
            let o = ((9 - y) * (9 - y)) / 14;
            for x in -w..w {
                hd.set(
                    hx + x + if side { -o } else { o },
                    hy - 9 + y,
                    if x > w - 2 - y / 5 {
                        r[1]
                    } else if x == -w {
                        r[3]
                    } else {
                        r[2]
                    },
                )
            }
        }
        let g = ramp(0xe0b040);
        hd.rect(hx - 7, hy + 1, 14, 1, g[2]);
        hd.rect(hx + 3, hy + 1, 4, 1, g[1]);
        for x in -11..11 {
            let e = !(-9..9).contains(&x);
            if !e {
                hd.set(hx + x, hy + 2, r[3]);
                hd.set(hx + x, hy + 3, r[2]);
                hd.set(hx + x, hy + 4, r[1])
            } else {
                hd.set(hx + x, hy + 2, r[2]);
                hd.set(hx + x, hy + 3, r[1])
            }
        }
        hd.set(hx - 3, hy - 1, rgb(0xffe8a0));
        hd.set(hx + 2, hy - 3, rgb(0xffe8a0));
        if !back {
            hd.rect(hx - 1, hy, 2, 2, rgb(0xffe8a0))
        }
    }
    if has("hat_detective") {
        let r = ramp(0xa87848);
        for y in -3..4 {
            let i = match y {
                -3 => 4,
                -2 => 2,
                -1 => 1,
                _ => 0,
            };
            for x in -8 + i..8 - i {
                let k = if x > 3 {
                    1
                } else if x < -5 {
                    3
                } else {
                    2
                };
                hd.set(hx + x, hy + y, if y.rem_euclid(3) == 0 || x.rem_euclid(4) == 0 { mix(r[k], r[0], 0.45) } else { r[k] })
            }
        }
        hd.rect(hx - 1, hy - 4, 2, 1, r[1]);
        if !back {
            let o = if side { 5 } else { 0 };
            hd.rect(hx - 5 + o, hy + 4, 10, 1, r[3]);
            hd.rect(hx - 6 + o, hy + 3, 12, 1, r[3]);
            hd.rect(hx - 4 + o, hy + 5, 8, 1, r[1])
        }
        if side {
            hd.rect(hx - 3, hy + 4, 3, 5, r[2]);
            hd.rect(hx - 1, hy + 4, 1, 5, r[1])
        } else {
            hd.rect(hx - 9, hy + 1, 2, 7, r[2]);
            hd.rect(hx + 7, hy + 1, 2, 7, r[1])
        }
    }
    if has("turban") {
        let r = ramp(0xa04838);
        for y in -6..4 {
            let i = match y {
                -6 => 5,
                -5 => 3,
                -4 => 1,
                3 => 1,
                _ => 0,
            };
            for x in -8 + i..8 - i {
                let cx = x - if side { 4 } else { 0 };
                let fold = (y * 2 + cx * cx / 7 + 40) % 5;
                hd.set(
                    hx + x,
                    hy + y,
                    if fold == 0 || x > 5 {
                        r[1]
                    } else if fold == 1 && x < 3 {
                        r[3]
                    } else {
                        r[2]
                    },
                )
            }
        }
        if !back {
            let o = if side { 5 } else { 0 };
            hd.rect(hx - 1 + o, hy - 1, 2, 3, rgb(0xe8b83c));
            hd.set(hx - 1 + o, hy, rgb(0x48c0a8));
            hd.line(hx + o, hy - 2, hx + 1 + o, hy - 7, rgb(0x3aa890));
            hd.line(hx + 1 + o, hy - 3, hx + 2 + o, hy - 8, rgb(0x70d8c0))
        }
    }
    if has("kerchief") {
        let r = ramp(0xe0a040);
        for y in -2..4 {
            let i = match y {
                -2 => 4,
                -1 => 2,
                0 => 1,
                _ => 0,
            };
            for x in -8 + i..8 - i {
                hd.set(
                    hx + x,
                    hy + y,
                    if (x + 40) % 4 == (y + 8) % 2 * 2 && y % 2 == 0 {
                        rgb(0xfff4d8)
                    } else if x > 4 || y == 3 {
                        r[1]
                    } else if x < -5 {
                        r[3]
                    } else {
                        r[2]
                    },
                )
            }
        }
        if back {
            for y in 4..9 {
                let w = 8 - (y - 3) * 3 / 2;
                hd.rect(hx - w, hy + y, w * 2, 1, if y == 8 { r[1] } else { r[2] })
            }
        } else {
            hd.rect(hx - 11, hy + 2, 3, 2, r[1]);
            hd.rect(hx - 10, hy + 4, 2, 2, r[1])
        }
    }
    if has("headband") {
        for x in -8..8 {
            let y = hy + 2 + (x < -5 || x > 4) as i32 - back as i32;
            if hd.on(hx + x, y) {
                hd.set(hx + x, y, if x > 3 { accent[2] } else { accent[3] });
                hd.set(hx + x, y + 1, accent[1])
            }
        }
        if !back {
            hd.rect(hx - 11, hy + 3, 3, 2, accent[2]);
            hd.rect(hx - 10, hy + 5, 2, 2, accent[1])
        }
    }
    if has("goggles") {
        let y = hy + 1;
        hd.rect(hx - 7, y + 1, 14, 1, rgb(0x4a3028));
        for x in if side {
            vec![hx + 2]
        } else if back {
            vec![]
        } else {
            vec![hx - 5, hx + 1]
        } {
            hd.rect(x, y, 4, 3, rgb(0xd09a48));
            hd.rect(x + 1, y + 1, 2, 1, rgb(0x5a9cb8));
            hd.set(x + 1, y, rgb(0xf0d090))
        }
    }
    if has("feather") {
        hd.line(hx - 7, hy + 4, hx - 9, hy - 4, rgb(0x3aa890));
        hd.line(hx - 8, hy + 2, hx - 10, hy - 3, rgb(0x70d8c0));
        hd.set(hx - 9, hy - 5, rgb(0x70d8c0))
    }
    if has("pencil") && !back {
        let x = if side { hx - 4 } else { hx - 9 };
        hd.rect(x, hy + 6, 1, 1, rgb(0xe0909c));
        hd.line(x + 1, hy + 6, x + 4, hy + 4, rgb(0xe8b440));
        hd.set(x + 4, hy + 4, rgb(0xf0dcb8))
    }
    if has("needle") {
        hd.line(hx - 9, hy - 3, hx - 5, hy - 1, rgb(0xc88a4c));
        hd.rect(hx - 10, hy - 4, 2, 2, accent[2])
    }
    if has("flower") && !back {
        let (x, y) = if side { (hx - 3, hy + 3) } else { (hx - 6, hy + 2) };
        for (dx, dy) in [(0, -1), (-1, 0), (1, 0), (0, 1)] {
            hd.set(x + dx, y + dy, rgb(0xf47ca4))
        }
        for (dx, dy) in [(-1, -1), (1, 1), (1, -1), (-1, 1)] {
            hd.set(x + dx, y + dy, rgb(0xffb0c8))
        }
        hd.set(x, y, rgb(0xffe070));
        hd.set(x - 2, y + 1, rgb(0x5aa050))
    }
    if has("antennae") {
        for s in [-1, 1] {
            let g = rgb(0xf4dc98);
            let a = hx + if s < 0 { -3 } else { 2 };
            hd.line(a, hy - 2, a, hy - 5, g);
            hd.line(a + s, hy - 6, a + s * 3, hy - 7, g);
            hd.rect(a + if s < 0 { -5 } else { 4 }, hy - 8, 2, 2, rgb(0xffc850))
        }
    }
    hd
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
