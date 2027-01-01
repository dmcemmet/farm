//! Skull, face and hair, on a layer of their own.
use super::*;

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
                "buzz" => ".23444444444432.",
                "flattop" => ".67777777777776.",
                "undercut" | "quiff" | "topknot" | "curltop" | "slick" => "1345666666665431",
                "shaggy" => "3465767676675643",
                "wild" => "3576776777677653",
                _ => DOME,
            },
            match hs {
                "crew" => ".79aaaaaaaaaa97.",
                "sidecut" => "89aabbbbbbbbaa98",
                "buzz" | "flattop" | "topknot" | "undercut" | "quiff" | "curltop" => ".79aaaaaaaaaa97.",
                "slick" => "8aabbccccccbbaa8",
                "spiky" | "swept" | "short" | "parted" | "curtains" => "8aabbabbbababba8",
                _ => "9abbbbbbbbbbbba9",
            },
        ),
        Dir::Down => match hs {
            "crew" => (".34555555555543.", ".643222222222346"),
            "spiky" => ("3576976986976853", "8865453543545688"),
            "buzz" => (".23444444444432.", ".632222222222236."),
            "parted" => ("2456566777766542", "7763222334455678"),
            "quiff" => ("1357888999998753", "7643332222223467"),
            "undercut" => ("1345667778888741", "7632223344566787"),
            "flattop" => (".67777777777776.", ".643222222222346"),
            "curtains" => ("2456776556776542", "8876543223456788"),
            "shaggy" => ("3465767676675643", "aa865645546568aa"),
            "topknot" | "slick" => ("1245666666665421", "7632222222222367"),
            "curltop" => ("1245666666665421", "7643333333333467"),
            "swept" => ("2456778889989742", "8855545443443578"),
            "wild" => ("3576776777677653", "dd965545455459dd"),
            "sidecut" => ("2456666666666531", "9976554433322355"),
            "tied" => ("1245666666665421", "9843222222223489"),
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
            "buzz" => (".2344444444431..", ".78875445322222."),
            "parted" => ("245666677777642.", "89aa97455332333."),
            "quiff" => ("1245666789aa96..", ".78875444322222."),
            "undercut" => ("124566677777642.", ".78875444323333."),
            "flattop" => (".6777777777776..", ".78875445322222."),
            "curtains" => ("245666677766542.", "8aaa97555455665."),
            "shaggy" => ("346576767667564.", "abbba9767454545."),
            "topknot" => ("124566666666531.", "8999875444222222"),
            "slick" => ("234566666666531.", "bba9875444222222"),
            "curltop" => ("124566666666642.", ".78875444333333."),
            "swept" => ("245666777889a8..", "8aaa98557454454."),
            "wild" => ("356767767776542.", "dddddcb97455455."),
            "sidecut" => ("245666666666542.", "8aa9866555545553"),
            "tied" => ("234566666666531.", "ccba864443222222"),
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
            // turned to the side, the near eye looks out from under the fringe
            let e = match i {
                6 if dir == Dir::Right => e.min(7),
                7..=14 if dir == Dir::Right => e.min(5),
                _ => e,
            };
            h.rect(hx - 8 + i as i32, hy + 4 - t, 1, e - (4 - t) + 1, col)
        }
    }
}

/// Hair that falls past the shoulders, down to `len` rows below the crown.
pub(super) fn tresses(h: &mut Img, hs: &str, hx: i32, hy: i32, len: i32, side: bool, sw: i32) {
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
fn strands(h: &mut Img, col: u32, hx: i32, hy: i32, soft: bool, side: bool) {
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
                let (i, j) = (dx + 40, dy + 30);
                let (u, v) = ((i + (j / 3) % 2 * 2) % 4, j % 3);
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
            } else if side && dy > 2 && dx < -1 {
                // combed back from the brow, in long curves
                if (dx + dy / 3 + 80) % 4 == 0 {
                    groove
                } else if dx < -6 {
                    r[1]
                } else {
                    base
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

/// The head on its own layer: skull, face, hair and whatever is worn on it.
pub(super) fn head(l: &Look, dir: Dir, pose: Pose, hx: i32, hy: i32, sw: i32, blen: i32) -> Img {
    let has = |s: &str| l.has(s);
    let (side, back) = (dir == Dir::Right, dir == Dir::Up);
    let child = l.build == "child";
    let hs = l.hair.as_str();
    let skin = ramp(l.skin);
    let accent = ramp(0xd84c48);
    let r = ramp(l.haircol);
    let hair = rgb(l.haircol);
    let mut hd = Img::new(CW, CH);
    // the jaw, from under the ears to the chin: how far each row is drawn in
    let jaw: &[i32] = match () {
        _ if has("square") && has("you") => &[0, 0, 1],
        _ if has("square") => &[0, 1, 3],
        _ if has("roundface") => &[0, 1, 3],
        _ if has("heart") => &[1, 4, 5],
        _ if has("longface") => &[1, 1, 2, 3],
        _ => &[1, 2, 4],
    };
    let chin = 8 + jaw.len() as i32;
    // skull: rows from the crown, inset each side
    for y in 0..=chin {
        let i = match y {
            0 => 4,
            1 => 2,
            2 => 1,
            3..=8 => 0,
            _ => jaw[y as usize - 9],
        };
        let (a, b) =
            if side { (-7 + i + (y > 8) as i32 * 2, 7 - if y > 8 { (i - 1).max(0) } else { i }) } else { (-7 + i, 7 - i) };
        for x in a..b {
            hd.set(
                hx + x,
                hy + y,
                if x == b - 1 || y == chin && x > 0 {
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
            } else if has("fresh") && !fem {
                0.26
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
        let brow = if hs == "bald" && !has("you") {
            rgb(0xb8b0ac)
        } else if hs == "balding" && !has("you") {
            r[2]
        } else {
            r[1]
        };
        let thick = has("thickbrow") || matches!(hs, "bald" | "balding") && !has("you");
        let plain = pose == Pose::Bust;
        if plain {
        } else if side {
            // three quarters on: the near eye whole, a sliver of the far one, and the nose between them
            hd.rect(hx - 2, hy + 9, 2, 1, blush);
            hd.set(hx + 5, hy + 9, mix(blush, skin[1], 0.3));
            eye(&mut hd, hx, -1);
            if pose == Pose::Blink {
                hd.set(hx + 5, ey + 2, ink)
            } else {
                hd.set(hx + 5, ey, ink);
                hd.set(hx + 5, ey + 1, deep);
                hd.set(hx + 5, ey + 2, if sleepy { deep } else { iris })
            }
            hd.set(hx + 4, hy + 8, skin[1]);
            if has("bignose") {
                hd.rect(hx + 3, hy + 8, 2, 1, skin[1]);
                hd.set(hx + 3, hy + 7, skin[3])
            }
            let lip = mix(skin[0], rgb(0xb04048), if fem { 0.6 } else { 0.35 });
            if has("grin") || has("sunny") {
                hd.rect(hx + 1, hy + 10, 4, 1, lip);
                hd.rect(hx + 2, hy + 10, 2, 1, 0xffff_ffff);
                hd.rect(hx + 2, hy + 11, 2, 1, lip)
            } else {
                hd.rect(hx + 2, hy + 10, 2, 1, lip);
                if has("smirk") || has("soft") || has("bold") {
                    hd.set(hx + 1, hy + 9, mix(lip, skin[2], 0.35))
                }
                if has("stern") {
                    hd.set(hx + 1, hy + 10, lip);
                    hd.set(hx + 2, ey - 1, brow)
                }
            }
            let b = if thick { brow } else { mix(brow, skin[2], 0.45) };
            hd.rect(hx - 1, ey - 2, if thick { 3 } else { 2 }, 1, b);
            hd.set(hx + 5, ey - 2, b);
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
            if has("grin") || has("sunny") {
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
            hd.rect(hx - 5, hy + 6, 2, 3, skin[3]);
            hd.set(hx - 4, hy + 7, skin[1]);
            hd.set(hx - 5, hy + 8, skin[1]);
            hd.rect(hx - 3, hy + 6, 1, 3, skin[1])
        } else {
            hd.rect(hx - 8, hy + 6, 1, 3, skin[2]);
            hd.rect(hx + 7, hy + 6, 1, 3, skin[1])
        }
        if !plain && has("scar") {
            hd.set(hx + 5, hy + 4, skin[4]);
            hd.set(hx + 5, hy + 9, skin[4])
        }
        if !plain && has("slash") && !side {
            // right down through one eye
            let c = mix(skin[0], rgb(0xb04848), 0.4);
            for y in [3, 4, 9, 10] {
                hd.set(hx + 3, hy + y, c)
            }
        } else if !plain && has("slash") {
            hd.set(hx + 1, hy + 3, mix(skin[0], rgb(0xb04848), 0.4));
            hd.set(hx, hy + 9, mix(skin[0], rgb(0xb04848), 0.4))
        }
        if !plain && has("bandaid") {
            hd.rect(hx + if side { 2 } else { -1 }, hy + 8, 3, 1, rgb(0xf8e4bc))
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
            hd.rect(hx + if side { -2 } else { -6 }, hy + 9, 2, 1, mix(skin[1], ink, 0.4));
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
                let (a, b): (i32, i32) = if side {
                    (
                        if y < 10 {
                            -4
                        } else if y < 12 {
                            -3
                        } else {
                            -w + 2
                        },
                        if y < 9 { -2 } else { (w + 1).min(6) },
                    )
                } else {
                    (-w, w)
                };
                for x in a..b {
                    if !side && (y < 9 && x.abs() < 6 && x != -7 || y == 9 && (x < -2 || x > 1) && (-5..5).contains(&x)) {
                        continue;
                    }
                    if side && y == 9 && (-1..5).contains(&x) {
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
                hd.rect(hx + 2, hy + 10, 2, 1, mix(skin[1], r[0], 0.4))
            } else {
                hd.rect(hx - 1, hy + 10, 2, 1, mix(skin[1], r[0], 0.4));
                hd.set(hx - 3, hy + 10, r[1]);
                hd.set(hx + 2, hy + 10, r[1])
            }
        }
        if !plain && has("mustache") {
            let r = if hs == "balding" && !has("you") { ramp(0xf0f0f4) } else { r };
            if side {
                hd.rect(hx - 1, hy + 9, 7, 1, r[2]);
                hd.set(hx - 2, hy + 8, r[3]);
                hd.set(hx + 3, hy + 9, r[1])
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
                lens(&mut hd, hx - 1);
                hd.rect(hx - 5, ey, 3, 1, g);
                hd.rect(hx + 4, ey - 1, 2, 1, g);
                hd.rect(hx + 4, ey + 3, 2, 1, g);
                hd.rect(hx + 6, ey, 1, 3, g)
            } else {
                lens(&mut hd, hx - 5);
                lens(&mut hd, hx + 1);
                hd.rect(hx - 7, ey, 1, 1, g);
                hd.rect(hx + 6, ey, 1, 1, g)
            }
        }
        if !plain && has("monocle") {
            let x = hx + if side { -1 } else { 1 };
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
            let x = hx + if side { -1 } else { 2 };
            hd.rect(x, ey, 3, 3, ink);
            hd.set(x, ey, rgb(0x4a4054));
            let k = mix(ink, skin[1], 0.35);
            if side {
                hd.line(hx - 6, ey - 1, x, ey, k);
                hd.line(x + 3, ey, hx + 6, ey - 2, k)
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
    let soft = matches!(hs, "curly" | "afro" | "curltop");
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
            "topknot" => {
                let (x, y) = if side { (hx - 4, hy - 3) } else { (hx, hy - 3) };
                h.ell(x as f32 - 0.5, y as f32, 2.6, 2.4, hair)
            }
            "curltop" => {
                for i in 0..7 {
                    let a = PI * (1.1 + i as f32 / 6.0 * 0.8);
                    let x = hx as f32 - 0.5 - side as i32 as f32;
                    h.ell(x + a.cos() * 6.4, hy as f32 + 4.0 + a.sin() * 6.6, 2.0, 2.0, hair)
                }
            }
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
    strands(&mut h, l.haircol, hx, hy, soft, side);
    // clipped close at the sides, so that the skin shows through
    if matches!(hs, "buzz" | "quiff" | "undercut" | "flattop" | "topknot" | "curltop") {
        for y in 0..12 {
            for x in -9..8 {
                let near = match (side, back) {
                    (true, _) => y > 3 + (hs == "undercut" || hs == "topknot") as i32 && x < 3,
                    (_, true) => y > 5,
                    _ => y > 1 && !(-6..6).contains(&x),
                };
                let p = h.get(hx + x, hy + y);
                if p >> 24 != 0 && (near || hs == "buzz") {
                    h.set(hx + x, hy + y, mix(p, skin[1], if near { 0.42 } else { 0.2 }))
                }
            }
        }
    }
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
    // the first grey comes in over the ears, a strand at a time
    if has("temples") {
        for y in hy + 3..hy + 10 {
            for x in hx - 8..hx + 8 {
                let d = if side { (x - hx + 2).abs() + 5 } else { (x * 2 + 1 - hx * 2).abs() / 2 };
                if h.on(x, y) && (5..8).contains(&d) && (x + y / 4) % 2 == 0 && y - hy > 9 - d {
                    h.set(x, y, mix(h.get(x, y), rgb(0xe8e4e0), 0.5))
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
            hd.rect(hx - 4, hy + 9, 1, 2, g)
        } else {
            hd.rect(hx - 8, hy + 9, 1, 2, g);
            hd.rect(hx + 7, hy + 9, 1, 2, g)
        }
    }

    hats::wear(&mut hd, l, dir, hx, hy);
    hd
}
