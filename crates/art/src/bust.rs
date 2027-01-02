//! Pixel portraits: a neighbour's own walking sprite, cropped to the bust and doubled,
//! with the face, hair, cloth and moods painted in at the finer grid.

use crate::canvas::*;
use crate::chars::{body, feminine, sprite, Pose};
use sim::data::Look;
use sim::Dir;

/// Side of a portrait in interface units.
pub const SIZE: i32 = 96;
/// Pixels along one side of the picture.
const N: i32 = 64;

/// Double a picture, rounding off the staircase corners (Scale2x).
fn double(s: &Img) -> Img {
    let mut o = Img::new(s.w * 2, s.h * 2);
    for y in 0..s.h {
        for x in 0..s.w {
            let (p, a, b, c, d) = (s.get(x, y), s.get(x, y - 1), s.get(x + 1, y), s.get(x - 1, y), s.get(x, y + 1));
            let q = [
                if c == a && c != d && a != b { a } else { p },
                if a == b && a != c && b != d { b } else { p },
                if d == c && d != b && c != a { c } else { p },
                if b == d && b != a && d != c { d } else { p },
            ];
            for (i, q) in q.iter().enumerate() {
                o.set(x * 2 + i as i32 % 2, y * 2 + i as i32 / 2, *q)
            }
        }
    }
    o
}

/// The picture itself, one pixel per pixel.
pub fn bust(l: &Look, mood: &str) -> Img {
    let has = |k: &str| l.has(k);
    let hs = l.hair.as_str();
    let (h0, _, sh, ..) = body(&l.build);
    let child = l.build == "child";
    let fem = feminine(l);
    let (skin, r) = (ramp(l.skin), ramp(l.haircol));
    // tall hats need the headroom; everyone else sits higher
    let up = if ["hat_wizard", "hat_top", "hat_chef", "antennae"].iter().any(|k| has(k)) {
        11
    } else if child {
        12
    } else if has("hat_wool") {
        10
    } else if l.build == "petite" && matches!(l.top.as_str(), "dress" | "shirt") {
        // a short waist: the frame ends before the skirt begins
        10
    } else {
        8
    };
    let mut im = double(&sprite(l, Dir::Down, Pose::Bust).crop(0, h0 - up, N / 2, N / 2));
    let t = up * 2; // crown of the skull
    let c = N / 2; // the face is symmetric about the line between c - 1 and c
    let neck = t + 24;
    let shoulder = neck + if child { 2 } else { 4 };
    let ink = mix(rgb(0x2a1a28), skin[0], 0.12);
    let is_skin = |p: u32| skin.contains(&p) || p == mix(skin[1], skin[2], 0.35);

    // ---- finer grain on hair and cloth ----
    let src = im.clone();
    // a sunny face is a smiling one even at rest
    let mood = if mood.is_empty() && has("sunny") { "happy" } else { mood };
    let soft = matches!(hs, "curly" | "afro" | "curltop") || has("turban");
    for y in 0..N {
        for x in 0..N {
            let p = src.get(x, y);
            if p >> 24 == 0 {
                continue;
            }
            let hairy = r[1..4].contains(&p)
                && (y < neck
                    || matches!(
                        hs,
                        "long" | "tied" | "flow" | "wild" | "wavy" | "locs" | "braid" | "ponytail" | "pigtails" | "bob"
                    )
                    || has("longbeard"));
            let mut q = p;
            if hairy && soft {
                // a small curl in every clump
                let k = hash(x / 3, y / 3, 5) % 4;
                if (x % 3, y % 3) == (1, 0) && k > 0 {
                    q = mix(p, r[3], 0.55)
                } else if (x % 3, y % 3) == (2, 2) {
                    q = mix(p, r[1], 0.7)
                }
            } else if hairy && !matches!(hs, "crew" | "bald" | "buzz") {
                // strands fan out from the crown and then fall straight
                let spread = ((y - t + 10) as f32 / 18.0).clamp(0.3, 1.0);
                let u = ((x as f32 - c as f32 + 0.5) / spread + 60.0) as i32;
                if u % 5 == 0 {
                    q = mix(p, r[0], 0.28)
                } else if u % 5 == 2 && (y / 4 + u / 5) % 3 != 0 {
                    q = mix(p, r[3], 0.4)
                }
            } else if !is_skin(p) && y > shoulder {
                // cloth gathers at the armpit and falls away from the shoulder
                for k in [-1, 1] {
                    let d = (x * 2 + 1 - N) * k / 2;
                    let a = sh * 2 - 3;
                    let v = y - shoulder;
                    if v > 4 && d == a - (v - 4) / 2 && v < 13 || v > 1 && v < 8 && d == a - 3 - v / 3 {
                        q = tone(p, -0.55)
                    } else if v > 4 && d == a - 1 - (v - 4) / 2 && v < 12 {
                        q = tone(p, 0.45)
                    }
                }
            }
            // light from the upper left, shade on the lower right
            if !src.on(x - 1, y) || !src.on(x, y - 1) {
                q = tone(q, 0.55)
            } else if !src.on(x + 1, y) || !src.on(x + 2, y) {
                q = tone(q, -0.45)
            }
            im.set(x, y, q);
        }
    }
    // the jaw throws a shadow on the neck and collar
    for y in neck + if has("longface") { 2 } else { 0 }..shoulder + 1 {
        for x in c - 5..c + 5 {
            let p = im.get(x, y);
            if is_skin(p) {
                im.set(
                    x,
                    y,
                    if y < neck + 2 {
                        mix(skin[1], skin[0], 0.45)
                    } else if x > c {
                        skin[1]
                    } else {
                        mix(skin[1], skin[2], 0.4)
                    },
                )
            }
        }
    }

    // things that stick out of the silhouette, before the ink goes on
    if has("wheat") {
        im.line(c + 3, t + 21, c + 13, t + 18, rgb(0xd8b048));
        for k in 0..4 {
            im.rect(c + 13 + k * 2, t + 17 - k + k % 2, 2, 2, rgb(if k % 2 == 0 { 0xf4dc80 } else { 0xdcb850 }))
        }
    }
    if has("pipe") {
        im.rect(c + 3, t + 21, 7, 2, rgb(0x4a2c24));
        im.rect(c + 9, t + 17, 5, 7, rgb(0x9a6040));
        im.rect(c + 12, t + 18, 2, 6, rgb(0x74442e));
        im.rect(c + 9, t + 17, 5, 1, rgb(0x3a2420));
        im.set(c + 10, t + 19, rgb(0xc88c60))
    }
    im.outline();

    // ---- face ----
    let ey = t + 12;
    let blush = mix(
        skin[2],
        rgb(0xe85a5c),
        if has("slash") {
            0.05
        } else if has("rosy") || has("sunburn") || mood == "love" {
            0.5
        } else if fem || child {
            0.34
        } else if has("fresh") {
            0.28
        } else {
            0.18
        },
    );
    let beard = has("beard") || has("longbeard");
    // modelling: temple light, cheek shade, nose
    for y in t + 6..t + 23 {
        for x in c - 14..c + 14 {
            if im.get(x, y) == skin[2] {
                let d = x - c;
                if d > 10 || y > t + 20 && d > 4 {
                    im.set(x, y, mix(skin[1], skin[2], 0.4))
                } else if d < -9 && y < t + 16 {
                    im.set(x, y, mix(skin[2], skin[3], 0.6))
                }
            }
        }
    }
    for (x, w) in [(c - 13, 6), (c + 7, 6)] {
        for k in 0..3 {
            for i in 0..w {
                if (k == 1 || i > 0 && i < w - 1) && is_skin(im.get(x + i, t + 18 + k)) {
                    im.set(x + i, t + 18 + k, mix(blush, skin[2], if k == 1 { 0.0 } else { 0.45 }))
                }
            }
        }
        if fem || child {
            for i in [1, 3] {
                im.over(x + i + 1, t + 18, mix(blush, rgb(0xffe8e0), 0.4))
            }
        }
    }
    let big = has("bignose") as i32;
    im.rect(c - 1, t + 17, 2 + big, 1, skin[1]);
    im.set(c + 1 + big, t + 16, skin[1]);
    if big > 0 {
        im.rect(c - 1, t + 18, 3, 1, mix(skin[1], skin[0], 0.4))
    }
    im.set(c - 1, t + 15, skin[3]);
    im.set(c - 1, t + 16, mix(skin[3], skin[4], 0.5));
    if has("freckles") {
        for (x, y) in [(-9, 17), (-7, 18), (-10, 19), (-5, 17), (5, 17), (7, 18), (9, 17), (10, 19)] {
            im.set(c + x, t + y, mix(skin[1], rgb(0xa8503c), 0.35))
        }
    }
    if matches!(l.build.as_str(), "elder") || has("wrinkles") || hs == "balding" && !has("you") {
        for k in [-1, 1] {
            let m = if k < 0 { c - 1 } else { c };
            im.line(m + k * 6, t + 19, m + k * 7, t + 21, mix(skin[1], skin[2], 0.25));
            im.rect(m + k * 7 - 1, t + 18, 3, 1, mix(skin[1], skin[2], 0.4))
        }
    }

    // forty is a crease or two, sixty is all of them
    if has("lines") || has("you") && has("wrinkles") {
        let p = mix(skin[1], skin[2], if has("wrinkles") { 0.1 } else { 0.45 });
        for k in [-1, 1] {
            let m = if k < 0 { c - 1 } else { c };
            im.line(m + k * 6, t + 19, m + k * 7, t + 21, p);
            for y in [t + 14, t + 16] {
                if is_skin(im.get(m + k * 12, y)) {
                    im.set(m + k * 12, y, p)
                }
            }
        }
        if has("wrinkles") {
            im.rect(c - 4, t + 6, 8, 1, mix(p, skin[2], 0.3))
        }
    }

    // eyes, written from the outer corner inwards
    let sleepy = has("sleepy") || has("droop");
    let keen = has("keen");
    let round = has("roundeyes") || child;
    let dark = (skin[2] >> 8 & 255) < 0x70;
    let iris = mix(rgb(l.eye), 0xffff_ffff, if dark { 0.18 } else { 0.04 });
    let (deep, lit) = (mix(rgb(l.eye), ink, 0.62), mix(iris, 0xffff_ffff, 0.42));
    let white = mix(0xffff_ffff, skin[3], 0.1);
    let patch = has("eyepatch");
    let rows: Vec<(i32, &str)> = match mood {
        "happy" => vec![(0, "...KK.."), (1, "..KKKK."), (2, ".KK..KK"), (3, ".K....K")],
        "surprised" => vec![
            (-2, "..KKKK."),
            (-1, ".KWWWWK"),
            (0, ".WWDDWW"),
            (1, ".WDPPDW"),
            (2, ".WDPPDW"),
            (3, ".WIPPIW"),
            (4, ".WWIIWW"),
            (5, "..WWWW."),
        ],
        _ => {
            let mut v = if round {
                vec![
                    (-2, "..KKKK."),
                    (-1, ".KKKKKK"),
                    (0, "KWDDDDw"),
                    (1, ".WDPPDw"),
                    (2, ".WDPPDw"),
                    (3, ".WIPPIw"),
                    (4, ".WIIIIw"),
                    (5, "..LLLL."),
                ]
            } else if fem {
                vec![(-1, "..KKKK."), (0, ".KKKKKK"), (1, "KWDDDDw"), (2, ".WDPPDw"), (3, ".WIPPIw"), (4, "..ILLI.")]
            } else {
                vec![(0, ".KKKKK."), (1, ".WDDDw."), (2, ".WDPDw."), (3, ".WIPIw."), (4, "..LLL..")]
            };
            // heavy lids come down a row; so do the lids of the sad and the cross
            if sleepy && mood != "love" || matches!(mood, "sad" | "angry") {
                let y0 = v[0].0;
                v.remove(0);
                if v[0].1.starts_with(".KKK") {
                    v.remove(0);
                }
                v.insert(0, (y0 + 1, ".ssssss"));
                v.insert(1, (v[1].0, if fem { "KKKKKKK" } else { ".KKKKKK" }));
                v.remove(2);
            }
            if keen && !round {
                let y = v.iter().find(|a| a.1.contains('K')).unwrap().0;
                v.push((y - 1, "KK....."))
            }
            v
        }
    };
    for k in [-1, 1] {
        if patch && k > 0 {
            continue;
        }
        for (y, s) in &rows {
            for (i, ch) in s.chars().enumerate() {
                let x = if k < 0 { c - 11 + i as i32 } else { c + 10 - i as i32 };
                let p = match ch {
                    'K' => ink,
                    'W' => white,
                    'w' => mix(white, skin[1], 0.35),
                    'D' => deep,
                    'P' => mix(ink, deep, 0.12),
                    'I' => iris,
                    'L' => lit,
                    's' => mix(skin[1], skin[2], 0.3),
                    _ => continue,
                };
                im.set(x, ey + y, p);
            }
        }
        if mood != "happy" {
            // one big glint towards the light, a small one across from it
            let x = if k < 0 { c - 9 } else { c + 5 + (!fem && !round) as i32 };
            let y = ey
                + if sleepy || matches!(mood, "sad" | "angry") {
                    2
                } else if round {
                    0
                } else {
                    1
                };
            im.rect(x, y, if round || fem { 2 } else { 1 }, if round || mood == "love" { 2 } else { 1 }, 0xffff_ffff);
            im.set(x, y + 1, 0xffff_ffff);
            im.set(x + 2 + (fem || round) as i32, ey + 3, lit);
            for i in 0..3 {
                let x = if k < 0 { c - 8 + i } else { c + 5 + i };
                let y = ey + if round || mood == "surprised" { 6 } else { 5 };
                if is_skin(im.get(x, y)) {
                    im.set(x, y, mix(skin[1], skin[2], 0.35))
                }
            }
        }
    }

    // brows show through the fringe
    let bc = if !has("you") && (hs == "bald" || hs == "balding" && !has("beard")) {
        rgb(0xc4bcc0)
    } else if dark && l.haircol != 0xe8e4f0 {
        mix(r[1], ink, 0.35)
    } else {
        r[1]
    };
    let thick = has("thickbrow") || matches!(hs, "bald" | "balding") && !has("you");
    for k in [-1, 1] {
        if patch && k > 0 {
            continue;
        }
        for i in 0..7 {
            // from the nose outwards
            let lift = match mood {
                "sad" => [2, 2, 1, 1, 0, 0, -1][i],
                "angry" => [-2, -1, -1, 0, 1, 1, 1][i],
                "surprised" => [2, 3, 3, 3, 3, 2, 2][i],
                "happy" | "love" => [1, 1, 2, 2, 2, 1, 0][i],
                _ if has("stern") => [-1, -1, 0, 0, 1, 1, 0][i],
                _ if has("bold") => [-1, 0, 0, 1, 2, 2, 1][i],
                _ if has("worried") => [2, 2, 1, 1, 0, 0, -1][i],
                _ if has("smirk") && k > 0 => [1, 1, 2, 2, 2, 1, 1][i],
                _ if has("wistful") || has("shy") => [1, 1, 1, 0, 0, 0, -1][i],
                _ => [0, 0, 1, 1, 1, 0, 0][i],
            };
            let x = if k < 0 { c - 5 - i as i32 } else { c + 4 + i as i32 };
            for j in 0..1 + (thick && i < 6) as i32 {
                let y = ey - 4 - lift - j;
                let p = im.get(x, y);
                if p >> 24 == 0 {
                    continue;
                }
                im.set(x, y, mix(bc, p, if is_skin(p) { 0.0 } else { 0.45 }))
            }
        }
    }

    // ---- mouth, and the hair round it ----
    let my = t + 20;
    let lip = if beard { mix(skin[0], rgb(0x7a2c34), 0.5) } else { mix(skin[0], rgb(0x9a3440), if fem { 0.65 } else { 0.35 }) };
    let rose = mix(skin[1], rgb(0xd85a64), if fem { 0.6 } else { 0.15 });
    let mut dots = |v: &[(i32, i32, i32)], p: u32| {
        for (x, y, w) in v {
            im.rect(c + x, my + y, *w, 1, p)
        }
    };
    match mood {
        "happy" | "love" => {
            dots(&[(-4, -1, 1), (3, -1, 1), (-4, 0, 8), (-3, 3, 6)], lip);
            dots(&[(-3, 0, 6)], 0xffff_ffff);
            dots(&[(-3, 1, 6), (-3, 2, 6)], rgb(0x7a2434));
            dots(&[(-1, 2, 3)], rgb(0xe8808a));
            dots(&[(-4, 1, 1), (3, 1, 1)], lip)
        }
        "sad" => {
            dots(&[(-2, 0, 4), (-3, 1, 1), (2, 1, 1)], lip);
            dots(&[(-1, 2, 2)], skin[1])
        }
        "angry" => {
            dots(&[(-3, -1, 6), (-4, 0, 1), (3, 0, 1), (-4, 1, 8)], lip);
            dots(&[(-3, 0, 6)], white);
            dots(&[(0, 0, 1)], mix(white, lip, 0.3))
        }
        "surprised" => {
            dots(&[(-1, -1, 3), (-2, 0, 5), (-2, 1, 5), (-2, 2, 5), (-1, 3, 3)], lip);
            dots(&[(-1, 0, 3), (-1, 1, 3)], rgb(0x5a1c2c));
            dots(&[(-1, 2, 3)], rgb(0xd86a78))
        }
        _ if has("grin") => {
            dots(&[(-5, -1, 1), (4, -1, 1), (-4, 0, 8), (-3, 2, 6)], lip);
            dots(&[(-3, 0, 6), (-3, 1, 6)], 0xffff_ffff);
            dots(&[(-4, 1, 1), (3, 1, 1)], lip);
            if has("gaptooth") {
                dots(&[(0, 0, 1), (0, 1, 1)], lip)
            } else {
                dots(&[(-3, 1, 6)], mix(0xffff_ffff, rose, 0.2))
            }
        }
        _ if has("stern") => {
            dots(&[(-3, 0, 7), (-4, 1, 1), (4, 1, 1)], lip);
            dots(&[(-1, 2, 3)], skin[1])
        }
        _ if has("bold") => {
            dots(&[(-4, -1, 1), (4, -2, 1), (-3, 0, 2), (3, -1, 1), (-1, 1, 4)], lip);
            dots(&[(-1, 0, 4)], 0xffff_ffff);
            dots(&[(-1, 2, 3)], skin[1])
        }
        _ if has("worried") => {
            dots(&[(-2, 0, 4), (-3, 1, 1), (2, 1, 1)], lip);
            dots(&[(-1, 2, 2)], skin[1])
        }
        _ if has("shy") => {
            dots(&[(-1, 0, 3)], lip);
            dots(&[(-1, 2, 2)], skin[1])
        }
        _ => {
            dots(&[(-2, 0, 4)], lip);
            dots(&[(-1, 1, 2)], rose);
            if fem {
                dots(&[(-1, -1, 1), (0, -1, 1)], rose)
            } else {
                dots(&[(-1, 2, 2)], skin[1])
            }
            if has("smirk") {
                dots(&[(2, -1, 1), (3, -2, 1)], lip)
            } else if has("wistful") {
                dots(&[(-3, 0, 1), (2, 0, 1)], mix(lip, skin[2], 0.55))
            } else {
                dots(&[(-3, -1, 1), (2, -1, 1)], mix(lip, skin[2], 0.3))
            }
        }
    }
    if has("mustache") || beard {
        let g = if hs == "balding" && !beard && !has("you") { ramp(0xf0f0f4) } else { r };
        let w = if beard { 6 } else { 8 };
        for k in [-1, 1] {
            for i in 0..w {
                let x = if k < 0 { c - 1 - i } else { c + i };
                let y = my - 3 + i / 4 - if hs == "balding" && i > 5 { 2 } else { 0 };
                let h = if i == w - 1 { 1 } else { 2 };
                im.rect(x, y, 1, h, if beard { mix(g[1], g[2], 0.35) } else { g[2] });
                im.set(x, y, if k < 0 && i > 0 && i < 5 { g[3] } else { g[2] });
                im.set(x, y + h - 1 + (h == 2) as i32, mix(g[1], g[0], beard as i32 as f32 * 0.4))
            }
        }
        im.set(c - 1, my - 3, g[1]);
    }

    // ---- marks and things worn on the face ----
    if has("stubble") {
        for y in my - 1..neck {
            for x in c - 13..c + 13 {
                let p = im.get(x, y);
                if (is_skin(p) || p == mix(skin[1], skin[2], 0.4)) && (y > my + 1 || (x - c).abs() > 6) {
                    im.set(x, y, mix(p, r[1], if (x + y) % 2 == 0 { 0.32 } else { 0.18 }))
                }
            }
        }
    }
    if has("mole") {
        im.set(c - 6, my - 1, ink)
    }
    if has("scar") {
        im.line(c + 11, t + 7, c + 8, t + 11, skin[4]);
        im.line(c + 8, t + 18, c + 7, t + 20, skin[4])
    }
    if has("twoswords") || has("onesword") {
        // crossed on his back, so there is a hilt over each shoulder
        let over = im.clone();
        let (ax, ay) = (-0.42f32, -0.91f32);
        for (k, (wrap, steel)) in
            [(0x3c3430u32, 0xa09c90u32), (0x6a4630, 0xdce2e8)].into_iter().enumerate().take(if has("onesword") { 1 } else { 2 })
        {
            let (w, g, case) = (ramp(wrap), ramp(steel), ramp(0x54423a));
            let (bx, by) = (14.5, shoulder as f32 + 7.0);
            for y in 0..N {
                for side in 0..N {
                    let x = if k == 1 { side } else { N - 1 - side };
                    let (dx, dy) = (side as f32 + 0.5 - bx, y as f32 + 0.5 - by);
                    // how far along it, and how far off to the side
                    let (u, v) = (dx * ax + dy * ay, dy * ax - dx * ay);
                    let lit = |wide: f32| {
                        if v < -wide * 0.3 {
                            3
                        } else if v < wide * 0.4 {
                            2
                        } else {
                            1
                        }
                    };
                    let p = if (0.0..11.0).contains(&u) && v.abs() < 2.4 {
                        case[lit(2.4)]
                    } else if (11.0..13.2).contains(&u) && v.abs() < 4.6 {
                        g[lit(4.6)]
                    } else if (13.2..24.0).contains(&u) && v.abs() < 1.8 {
                        w[if (u + v * 0.6) as i32 % 3 == 0 { 0 } else { lit(1.8) }]
                    } else if (24.0..27.2).contains(&u) && v.abs() < 2.5 {
                        g[lit(2.5)]
                    } else {
                        continue;
                    };
                    if !over.on(x, y) {
                        im.set(x, y, p)
                    }
                }
            }
        }
    }
    if has("slash") {
        let d = mix(skin[0], rgb(0xa84444), 0.35);
        for (y0, y1) in [(5, 11), (18, 23)] {
            for y in y0..y1 {
                let x = c + 9 - (y - 5) / 6;
                im.set(x, t + y, d);
                im.set(x - 1, t + y, skin[3])
            }
        }
    }
    if has("bandaid") {
        im.rect(c - 4, t + 16, 8, 2, rgb(0xf8dca8));
        im.rect(c - 1, t + 16, 2, 2, rgb(0xe4bc84));
        im.rect(c - 4, t + 18, 8, 1, mix(skin[1], ink, 0.15))
    }
    if has("tattoo") {
        for (x, y) in [(3, 0), (4, 1), (3, 2), (4, 3)] {
            im.over(c + x, neck + y, rgb(0x3a6078))
        }
    }
    if has("soot") {
        for (x, y, w) in [(-12, 18, 4), (-11, 20, 3), (5, 8, 3)] {
            im.rect(c + x, t + y, w, 1, mix(skin[1], ink, 0.4))
        }
    }
    if has("flour") {
        for (x, y, w) in [(-12, 17, 3), (-11, 18, 4), (-10, 20, 2)] {
            im.rect(c + x, t + y, w, 1, mix(skin[3], 0xffff_ffff, 0.8))
        }
    }
    let ring = |im: &mut Img, x: i32, g: u32| {
        let (w, y, h) = (10, ey - 2, 9);
        im.rect(x + 1, y, w - 2, 1, g);
        im.rect(x + 1, y + h, w - 2, 1, g);
        im.rect(x, y + 1, 1, h - 1, g);
        im.rect(x + w - 1, y + 1, 1, h - 1, g);
        for (a, b) in [(1, 6), (2, 7)] {
            let p = im.get(x + a, y + b);
            im.set(x + a, y + b, mix(p, 0xffff_ffff, 0.6))
        }
    };
    if has("glasses") {
        let g = rgb(0x5a382c);
        ring(&mut im, c - 12, g);
        ring(&mut im, c + 2, g);
        im.rect(c - 2, ey + 1, 4, 1, g);
        im.rect(c - 14, ey, 2, 1, g);
        im.rect(c + 12, ey, 2, 1, g)
    }
    if has("monocle") {
        let g = rgb(0xe8b83c);
        ring(&mut im, c + 2, g);
        for (a, b) in [(11, 7), (12, 9), (12, 11), (13, 13), (13, 15), (12, 17)] {
            im.set(c + a, ey + b, mix(g, ink, 0.2))
        }
    }
    if patch {
        im.line(c - 13, ey - 6, c + 4, ey - 1, ink);
        im.line(c + 11, ey, c + 14, ey + 1, ink);
        for (k, w) in [(-1, 9), (0, 9), (1, 9), (2, 8), (3, 7), (4, 5), (5, 3)] {
            im.rect(c + 7 - w / 2, ey + k, w, 1, ink)
        }
        im.rect(c + 4, ey, 4, 1, rgb(0x5a5064))
    }
    if has("earrings") {
        let g = rgb(0xffd050);
        for x in [c - 16, c + 14] {
            im.rect(x, t + 19, 2, 3, g);
            im.set(x + 1, t + 21, rgb(0xb88828));
            im.set(x, t + 19, rgb(0xfff0b0))
        }
    }
    if has("veil") {
        for y in t + 7..neck + 2 {
            for x in c - 19..c + 19 {
                let edge = x == c - 19 || x == c + 18;
                let net = (x + y) % 6 == 0 || (x - y).rem_euclid(6) == 0;
                let v = rgb(0xfff8e4);
                let p = im.get(x, y);
                if p >> 24 != 0 {
                    im.set(
                        x,
                        y,
                        mix(
                            p,
                            v,
                            if edge || y == neck + 1 {
                                0.55
                            } else if net {
                                0.24
                            } else {
                                0.07
                            },
                        ),
                    )
                } else if edge || net {
                    im.set(x, y, mix(v, rgb(0x8a8468), if edge { 0.4 } else { 0.2 }))
                }
            }
        }
    }

    // ---- mood marks, clear of the head ----
    let left = matches!(hs, "ponytail" | "bun") && !has("kerchief");
    let mark = |im: &mut Img, rows: &[&str], x: i32, y: i32, p: u32| {
        for e in [true, false] {
            for (j, s) in rows.iter().enumerate() {
                for (i, ch) in s.chars().enumerate() {
                    if ch == '#' {
                        let (x, y) = (x + i as i32, y + j as i32);
                        if e {
                            im.rect(x - 1, y, 3, 1, rgb(0x5a2438));
                            im.rect(x, y - 1, 1, 3, rgb(0x5a2438))
                        } else {
                            im.set(x, y, p)
                        }
                    }
                }
            }
        }
    };
    match mood {
        "love" => {
            for (x, y) in [(3, t + 8), (54, t), (55, t + 14)] {
                mark(&mut im, &["##.##", "#####", "#####", ".###.", "..#.."], x, y, rgb(0xf06a88));
                im.set(x + 1, y + 1, rgb(0xffd8e0))
            }
        }
        "sad" => {
            let x = c - 10;
            im.rect(x, ey + 5, 2, 3, rgb(0x9cd8f4));
            im.set(x, ey + 5, 0xffff_ffff);
            im.set(x + 1, ey + 8, rgb(0x5a9cc8))
        }
        "angry" => mark(
            &mut im,
            &["..#.#..", "..#.#..", "##...##", ".......", "##...##", "..#.#..", "..#.#.."],
            if left { 5 } else { 52 },
            t - 2,
            rgb(0xf05050),
        ),
        "surprised" => {
            let x = if left { 5 } else { 55 };
            mark(&mut im, &["##", "##", "##", "##", "..", "##"], x, t - 2, rgb(0xffe07a))
        }
        _ => {}
    }
    im
}

/// The bust at `s` screen pixels per interface unit, 96 units square. Moods: "", happy, sad, angry, surprised, love.
pub fn portrait(l: &Look, mood: &str, s: i32) -> Img {
    let b = bust(l, mood);
    let s = s.clamp(1, 5);
    let n = 96 * s;
    if n % N == 0 {
        let k = n / N;
        let mut o = Img::new(n, n);
        for y in 0..n {
            for x in 0..n {
                o.set(x, y, b.get(x / k, y / k))
            }
        }
        return o;
    }
    // one and a half screen pixels to a pixel somewhere: keep every pixel the same width by blending the seam
    let mut o = Img::new(n, n);
    let k = 3 * s;
    for y in 0..n {
        for x in 0..n {
            let mut a = [0u32; 4];
            for j in 0..2 {
                for i in 0..2 {
                    let p = b.get((x * 2 + i) / k, (y * 2 + j) / k);
                    let w = p >> 24;
                    a[3] += w;
                    for (h, a) in a.iter_mut().take(3).enumerate() {
                        *a += (p >> (h * 8) & 255) * w
                    }
                }
            }
            if a[3] > 0 {
                o.set(x, y, a[3] / 4 << 24 | a[2] / a[3] << 16 | a[1] / a[3] << 8 | a[0] / a[3])
            }
        }
    }
    o
}
