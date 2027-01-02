//! Trade signs: a picture of what goes on inside, big enough to read from across the square.
use crate::canvas::*;

/// What each letter in the drawings below is painted with.
const PAINT: &[(char, u32)] = &[
    ('w', 0xfff8ec),
    ('l', 0xdcc8a4),
    ('y', 0xf4cc58),
    ('o', 0xd8903c),
    ('b', 0x9c5e36),
    ('d', 0x2a1e20),
    ('s', 0xd4dae0),
    ('g', 0x8a929e),
    ('k', 0x596270),
    ('r', 0xdc5046),
    ('R', 0x9c3430),
    ('n', 0x78b850),
    ('N', 0x40783c),
    ('t', 0x74b8cc),
    ('T', 0x3c7c98),
];

/// What is painted on a shop's sign.
fn drawing(what: &str) -> &'static [&'static str] {
    match what {
        // a frothing tankard
        "mug" => &[
            "..ww..www....",
            ".wwwwwwwww...",
            "wwwlwwwwlww..",
            "wwwwwlwwwwwoo",
            ".ywwyywyywo.o",
            ".yyyyoyyoyo.o",
            ".yyyyoyyoyo.o",
            ".yyyyoyyoyo.o",
            ".yyyyoyyoyooo",
            ".yyyyoyyoyo..",
            ".oooooooooo..",
            ".bbbbbbbbbb..",
        ],
        // a full basket
        "basket" => &[
            "......bbb......",
            "....bb...bb....",
            "...b..NN...b...",
            "..brr.nn.oo.b..",
            "..rrrrnnnooob..",
            ".rrwrrrnnoyoo..",
            ".rrrrrRnnooooo.",
            "yoyoyoyoyoyoyoy",
            ".oyoyoyoyoyoyo.",
            ".yoboyoboyoboy.",
            "..oyoyoyoyoyo..",
            "..bbbbbbbbbbb..",
        ],
        // an old jar with figures on it
        "jar" => &[
            "...ooooo...",
            "....ooo....",
            ".oo.ooo.oo.",
            "o..ooooo..o",
            "o.yooooob.o",
            ".oyoooooboo",
            "..ddddddd..",
            "..odododo..",
            "..ddddddd..",
            "..yoooobb..",
            "...yooob...",
            "....ooo....",
            "...bbbbb...",
        ],
        "cross" => &[
            "....rrrr....",
            "....rrrr....",
            "....rrrr....",
            "....rrrr....",
            "rrrrrrrrrrrr",
            "rrrrrrrrrrrr",
            "rrrrrrrrrrrr",
            "RRRRrrrrRRRR",
            "....rrrr....",
            "....rrrr....",
            "....rrrr....",
            "....RRRR....",
        ],
        // a hammer coming down on an anvil
        "anvil" => &[
            ".....ggggg......",
            "bbbbbsssssg.....",
            "yyyybsssssg.....",
            ".....ggggg..y...",
            "..........y.....",
            "ssssssssssssssss",
            ".gsssssssssssgg.",
            "...ggsssssgg....",
            ".....ggggg......",
            ".....gsssg......",
            "....ggsssgg.....",
            "...gsssssssg....",
            "...kkkkkkkkk....",
        ],
        // a bunch, with one leaf
        "grapes" => &[
            "....bb...NN",
            "..nnnb..NNn",
            ".nNnnnbbnn.",
            "...rlrlrl..",
            "..rlrrlrrl.",
            "..rrrlrrlr.",
            "...rlrrlr..",
            "...rrrlrr..",
            "....rlrr...",
            "....rrlr...",
            ".....rr....",
        ],
        "saw" => &[
            "............yyy.",
            "...........yobby",
            "ssssssssssyob.yb",
            "ssssssssssyb..yb",
            "sssssssssgyb..yb",
            "gsssssssgg.ybbyb",
            ".s.s.s.s....yyb.",
            "................",
            "bbbbbbbbbbbbbbbb",
            "oyoooyoooyoooyoo",
            "ooooooooooooooob",
        ],
        "hen" => &[
            "..........rr...",
            ".........rrrr..",
            "w........wwww..",
            "ww......wwdwwoo",
            "wwww...wwwwwwo.",
            "lwwwwwwwwwwrr..",
            ".lwwwwwwwwwr...",
            ".wwwllllwwww...",
            "..wwwwlllwww...",
            "..lwwwwwwwwl...",
            "....lllllll....",
            ".....o...o.....",
            "....oo..oo.....",
        ],
        // a pot with its lid on, and steam
        "tea" => &[
            "......r.......",
            ".....rrr......",
            "....wwwww....w",
            ".ooowwwwwww.ww",
            "o..wrwwwrwwww.",
            "o..wwrwrwwwww.",
            "o..wwwrwwwwl..",
            ".o.wwrwrwwll..",
            "..owrwwwrwl...",
            "....wwwwll....",
            "..lllllllll...",
        ],
        "book" => &[
            "..wwww...wwww..",
            ".wwwwwwbwwwwww.",
            "wwwwwwwbwwwwwww",
            "wllllwwbwwllllw",
            "wwwwwwwbwwwwwww",
            "wllllwwbwwllllw",
            "wwwwwwwbwwwwwww",
            "wllllwwbwwllllw",
            "wwwwwwwbwwwwwww",
            "rwwwwwlblwwwwwr",
            "rrrrrrwbwrrrrrr",
            "RRRRRRRRRRRRRRR",
        ],
        // one big daisy
        "flower" => &[
            ".....www.....",
            "..ww.www.ww..",
            ".wwwwwwwwwww.",
            ".wwwwyyywwww.",
            "..wwyyyyyww..",
            "wwwwyyyyywwww",
            "wwwwyyyyywwww",
            "..wwyyyyyww..",
            ".wwwwyyywwww.",
            ".wwwwwwwwwww.",
            "..ww.www.ww..",
            ".....www.....",
        ],
        "letter" => &[
            "wwwwwwwwwwwwwww",
            "wlwwwwwwwwwwwlw",
            "wwlwwwwwwwwwlww",
            "wwwlwwwwwwwlwww",
            "wwwwlwwwwwlwwww",
            "wwwwwlrrrlwwwww",
            "wwwwwrrrrrwwwww",
            "wwwwwrryrrwwwww",
            "wwwwwRrrrRwwwww",
            "wwwwwwRRRwwwwww",
            "lllllllllllllll",
        ],
        "pretzel" => &[
            "..oooo...oooo..",
            ".oyyyyo.oyyyyo.",
            "oyb..oyoyo..byo",
            "oy....oyo....yo",
            "oy...oyoyo...yo",
            "oyb.oyb.byo.byo",
            ".oyoyo...oyoyo.",
            "..oyyo...oyyo..",
            "..oyooyyyooyo..",
            "...oyyyoyyyo...",
            "....bbb.bbb....",
        ],
        "anchor" => &[
            ".....sss.....",
            "....ss.ss....",
            ".....sss.....",
            "..sssssssss..",
            "..ggggsgggg..",
            "......s......",
            "......s......",
            "s.....s.....s",
            "sss...s...sss",
            ".ss...s...ss.",
            "..sss.s.sss..",
            "...gsssssg...",
            ".....ggg.....",
        ],
        "fish" => &[
            ".......TT.......",
            ".....TTTTT....T.",
            "...ttttttttt.TT.",
            "..ttttttTttttTT.",
            ".tdttttTttTttT..",
            "tttttttTttTttt..",
            "wwtttttTttTttT..",
            ".wwwwttttttttTT.",
            "..wwwwwwwtt..TT.",
            ".....www......T.",
            "......T.........",
        ],
        "lantern" => &[
            "....ooo....",
            "...o...o...",
            "...ooooo...",
            "..ooooooo..",
            ".ooooooooo.",
            "..oywwyyo..",
            "..oywwwyo..",
            "..oywwwyo..",
            "..oyywwyo..",
            "..oyyyyyo..",
            ".ooooooooo.",
            ".bbbbbbbbb.",
        ],
        _ => &[],
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Cut {
    Round,
    Oval,
    Plank,
    Slab,
    Arch,
    Lancet,
    Soft,
    /// No board: the thing itself, in iron or gilt, hung from a bar.
    Bare,
}

/// Every trade hangs out its own sort of sign: its shape, the edge and the ground.
fn made(what: &str) -> (Cut, u32, u32) {
    match what {
        "mug" => (Cut::Round, 0x747c88, 0x7c5238),
        "basket" => (Cut::Plank, 0xf0e4c4, 0x3f6a50),
        "jar" => (Cut::Arch, 0xdcd4d8, 0x807884),
        "cross" => (Cut::Round, 0x5a98b0, 0xf4f0e8),
        "saw" => (Cut::Slab, 0xc8a070, 0x54402f),
        "grapes" => (Cut::Oval, 0xc8a878, 0xf0e4c8),
        "hen" => (Cut::Arch, 0xf4ecdc, 0x5c7c70),
        "tea" => (Cut::Oval, 0xd8b060, 0x48685c),
        "book" => (Cut::Plank, 0xb0804c, 0x34423f),
        "flower" => (Cut::Round, 0xd8b878, 0x5c8a68),
        "letter" => (Cut::Soft, 0xf0e4c8, 0x9c4038),
        "anchor" => (Cut::Round, 0xd0b07c, 0x2c5464),
        "lantern" => (Cut::Lancet, 0xc89c50, 0x344440),
        _ => (Cut::Bare, 0, 0),
    }
}

/// Whether it is hung by itself from a bar.
pub fn bare(what: &str) -> bool {
    made(what).0 == Cut::Bare
}

/// A whole sign, hanging from its bracket.
pub fn board(what: &str) -> Img {
    let d = drawing(what);
    let (dw, dh) = (d.iter().map(|r| r.len()).max().unwrap_or(0) as i32, d.len() as i32);
    let (cut, rim, fill) = made(what);
    let (mw, mh) = match cut {
        Cut::Bare => (2, 2),
        Cut::Round => {
            let s = dw.max(dh) + 11;
            (s - dw, s - dh)
        }
        Cut::Oval => (14, 9),
        Cut::Plank if what == "basket" => (20, 6),
        Cut::Plank | Cut::Soft => (8, 6),
        Cut::Slab => (10, 6),
        Cut::Arch => (8, 10),
        Cut::Lancet => (10, 12),
    };
    let (w, h) = (dw + mw, dh + mh);
    let (ox, oy) = (mw / 2, if matches!(cut, Cut::Arch | Cut::Lancet) { mh - 4 } else { mh / 2 });
    let mut im = Img::new(w, h);
    let (fw, fh) = (w as f32, h as f32);
    let inside = |x: i32, y: i32, e: i32| {
        if x < e || y < e || x >= w - e || y >= h - e {
            return false;
        }
        let e = e as f32;
        let (u, v) = (x as f32 + 0.5 - fw / 2.0, y as f32 + 0.5 - fh / 2.0);
        let (rx, ry) = (fw / 2.0 - e, fh / 2.0 - e);
        let corner = |n: f32| (rx - u.abs()) + (ry - v.abs()) > n;
        match cut {
            Cut::Bare => false,
            Cut::Round | Cut::Oval => (u / rx).powi(2) + (v / ry).powi(2) <= 1.0,
            Cut::Plank => corner(1.0),
            Cut::Soft => corner(4.0),
            // sawn off the tree, bark and all
            Cut::Slab => {
                ry - v.abs() > hf(x / 3, (v > 0.0) as i32, 5) * 1.8 && rx - u.abs() > hf(y / 3, (u > 0.0) as i32, 6) * 2.4
            }
            Cut::Arch => v > -ry * 0.35 || (u / rx).powi(2) + ((v + ry * 0.35) / (ry * 0.65)).powi(2) <= 1.0,
            Cut::Lancet => v > 0.0 || (u.abs() / rx) + (v / ry).powi(2) * 0.95 <= 1.0,
        }
    };
    for y in 0..h {
        for x in 0..w {
            let c = if !inside(x, y, 0) {
                continue;
            } else if !inside(x, y, 1) {
                rgb(0x2c2024)
            } else if !inside(x, y, 2) {
                let l = if y < h / 3 {
                    1.0
                } else if y > h * 2 / 3 {
                    -1.0
                } else {
                    0.0
                };
                // rope is laid round the chandler's
                tone(rgb(rim), if what == "anchor" { [1.0, 0.0, -1.8][((x + y) % 3) as usize] } else { l })
            } else {
                let l = match what {
                    "mug" => [-1.2, 0.5, 0.0, 0.0][(x % 4) as usize],
                    "saw" => (noise(x as f32 / 7.0, y as f32, 3) - 0.5) * 2.6,
                    "jar" => (hf(x, y, 3) - 0.5) * 0.8,
                    "hen" => -((y % 5 == 0) as i32 as f32),
                    _ => 0.0,
                };
                tone(rgb(fill), if inside(x, y - 1, 2) { l } else { l - 1.3 })
            };
            im.set(x, y, c)
        }
    }
    if what == "basket" {
        // an ear of wheat on either side
        for k in 0..4 {
            for (x, s) in [(5, -1), (w - 6, 1)] {
                im.set(x + s * (k % 2), 5 + k * 2, rgb(0xe8c468));
                im.set(x - s * (k % 2), 6 + k * 2, rgb(0xb88c40))
            }
        }
    }
    for (y, row) in d.iter().enumerate() {
        for (x, k) in row.chars().enumerate() {
            if let Some(c) = PAINT.iter().find(|p| p.0 == k) {
                im.set(ox + x as i32, oy + y as i32, rgb(c.1))
            }
        }
    }
    if cut == Cut::Bare {
        im.outline()
    }
    im
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_drawing_is_even() {
        let all = [
            "mug", "basket", "jar", "cross", "anvil", "grapes", "saw", "hen", "tea", "book", "letter", "pretzel", "anchor",
            "fish", "lantern",
        ];
        for k in all {
            let d = super::drawing(k);
            assert!(!d.is_empty() && d.iter().all(|r| r.len() == d[0].len()), "{k}")
        }
    }
}
