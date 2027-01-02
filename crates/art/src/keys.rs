//! Pictures of the things you press: keycaps, mice, trackpads and controller buttons. Keys and buttons are 13 high, mice and trackpads 14.
use crate::canvas::*;
use crate::font;

const LINE: u32 = 0x1d1a18;
const IVORY: u32 = 0xe2d0a8;
const STEEL: u32 = 0x6a645e;
const GLOW: u32 = 0xe0a040;
/// The height of a key.
pub const H: i32 = 13;

fn write(im: &mut Img, x: i32, y: i32, t: &str, c: u32) {
    let mut x = x;
    for ch in t.chars() {
        if let Some(g) = font::GLYPHS.get(&font::norm(ch)) {
            for b in 0..g.h {
                for a in 0..g.w {
                    if g.on(a, b) {
                        im.set(x + a, y + b, rgb(c))
                    }
                }
            }
        }
        x += font::char_w(ch)
    }
}
/// Round-cornered slab: outline, then rows of colour from `f(row)`.
fn slab(im: &mut Img, x: i32, y: i32, w: i32, h: i32, cut: i32, f: impl Fn(i32) -> u32) {
    let inset = |j: i32, h: i32| (cut - j).max(cut - (h - 1 - j)).max(0);
    for j in 0..h {
        let e = inset(j, h);
        im.rect(x + e, y + j, w - e * 2, 1, rgb(LINE))
    }
    for j in 1..h - 1 {
        let e = inset(j, h).max(1);
        im.rect(x + e, y + j, w - e * 2, 1, f(j))
    }
}
/// A worn ivory keycap: the face sits on a darker skirt.
fn cap(t: &str) -> Img {
    let tw = font::raw_w(t);
    let w = (tw + 6).max(12);
    let mut im = Img::new(w, H);
    let r = ramp(IVORY);
    slab(&mut im, 0, 0, w, H, 1, |j| if j < 10 { r[2] } else { r[0] });
    im.rect(1, 1, w - 2, 1, r[4]);
    im.rect(1, 2, 1, 8, r[3]);
    im.rect(w - 2, 2, 1, 8, r[1]);
    im.rect(1, 10, w - 2, 1, r[1]);
    write(&mut im, (w - tw + 1) / 2, 2, t, 0x3a2c24);
    im
}
/// A mouse from above, drawn in a light line so it stands out on dark panels. `part` is lit: 1 left, 2 right, 3 wheel.
fn mouse(part: u8) -> Img {
    let (dark, lit) = (0x4a443e, GLOW);
    let mut im = Img::text(
        &[
            "...ooooo...",
            ".oollorroo.",
            ".olllorrro.",
            "ollllorrrro",
            "ollllorrrro",
            "ollllorrrro",
            "ooooooooooo",
            "obbbbbbbbbo",
            "obbbbbbbbbo",
            "obbbbbbbbbo",
            "obbbbbbbbbo",
            ".obbbbbbbo.",
            ".oobbbbboo.",
            "...ooooo...",
        ],
        &[('o', IVORY), ('b', dark), ('l', if part == 1 { lit } else { dark }), ('r', if part == 2 { lit } else { dark })],
    );
    if part == 3 {
        im.rect(4, 1, 3, 5, rgb(IVORY));
        im.rect(5, 1, 1, 5, rgb(lit));
        im.rect(4, 2, 3, 3, rgb(lit))
    }
    im
}
/// A trackpad and the fingers on it. 1 tap, 2 two-finger tap, 3 slide, 4 pinch, 5 two-finger double tap.
fn track(n: u8) -> Img {
    let mut im = Img::new(19, 14);
    let o = rgb(IVORY);
    let g = rgb(GLOW);
    im.rect(1, 0, 17, 14, o);
    im.rect(0, 1, 19, 12, o);
    im.rect(1, 1, 17, 12, rgb(0x4a443e));
    let dot = |im: &mut Img, x: i32, y: i32| {
        im.rect(x + 1, y, 2, 4, g);
        im.rect(x, y + 1, 4, 2, g)
    };
    match n {
        1 => dot(&mut im, 7, 5),
        2 => {
            dot(&mut im, 4, 5);
            dot(&mut im, 11, 5)
        }
        3 => {
            dot(&mut im, 3, 5);
            dot(&mut im, 12, 5);
            for (y, w) in [(2, 1), (3, 3)] {
                im.rect(9 - w / 2, y, w, 1, o);
                im.rect(9 - w / 2, 13 - y, w, 1, o)
            }
            im.rect(9, 4, 1, 6, o)
        }
        4 => {
            dot(&mut im, 2, 8);
            dot(&mut im, 13, 2);
            for (x, y) in [(7, 8), (8, 7), (9, 7), (10, 6), (11, 5)] {
                im.set(x, y, o)
            }
        }
        _ => {
            dot(&mut im, 2, 5);
            dot(&mut im, 7, 5);
            for (x, y) in [(13, 5), (15, 5), (14, 6), (13, 7), (15, 7)] {
                im.set(x, y, o)
            }
            im.rect(13, 9, 3, 1, o)
        }
    }
    im
}
/// A face button: a domed disc with its letter or shape cut in.
fn face(c: u32, mark: &str) -> Img {
    let mut im = Img::new(13, H);
    let r = ramp(c);
    for y in 0..13 {
        for x in 0..13 {
            let (dx, dy) = (x as f32 - 6.0, y as f32 - 6.0);
            let d = (dx * dx + dy * dy).sqrt();
            if d < 6.6 {
                im.set(
                    x,
                    y,
                    if d > 5.5 {
                        rgb(LINE)
                    } else if d > 4.5 {
                        if dy < -1.5 {
                            r[4]
                        } else if dy > 2.0 {
                            r[0]
                        } else {
                            r[2]
                        }
                    } else {
                        r[1]
                    },
                )
            }
        }
    }
    let ink = rgb(0xf6ead0);
    match mark {
        "cross" => {
            for i in 0..5 {
                im.set(4 + i, 4 + i, ink);
                im.set(8 - i, 4 + i, ink)
            }
        }
        "circle" => {
            for (x, y) in [(5, 4), (6, 4), (7, 4), (4, 5), (4, 6), (4, 7), (8, 5), (8, 6), (8, 7), (5, 8), (6, 8), (7, 8)] {
                im.set(x, y, ink)
            }
        }
        "square" => {
            for i in 0..5 {
                im.set(4 + i, 4, ink);
                im.set(4 + i, 8, ink);
                im.set(4, 4 + i, ink);
                im.set(8, 4 + i, ink)
            }
        }
        "triangle" => {
            for (x, y) in
                [(6, 3), (5, 4), (7, 4), (5, 5), (7, 5), (4, 6), (8, 6), (3, 7), (4, 7), (5, 7), (6, 7), (7, 7), (8, 7), (9, 7)]
            {
                im.set(x, y, ink)
            }
        }
        t => write(&mut im, (13 - font::raw_w(t) + 1) / 2, 2, t, 0xf6ead0),
    }
    im
}
/// Bumpers are flat bars with one shoulder; triggers hang lower and curve.
fn shoulder(t: &str, trigger: bool) -> Img {
    let left = t.ends_with('L') || t.starts_with('L');
    let w = font::raw_w(t) + 9;
    let r = ramp(STEEL);
    let mut im = Img::new(w, H);
    for j in 0..H {
        let (a, b) = if trigger {
            ((3 - j / 2).max(0) + (j - 9).max(0) / 2, (j - 10).max(0))
        } else {
            ((4 - j).max(0) + (j - 11).max(0), (1 - j).max(0) + (j - 11).max(0))
        };
        let (x, wd) = if left { (a, w - a - b) } else { (b, w - a - b) };
        im.rect(x, j, wd, 1, rgb(LINE));
        if j > 0 && j < H - 1 {
            im.rect(
                x + 1,
                j,
                wd - 2,
                1,
                if j == 1 {
                    r[4]
                } else if j == 2 {
                    r[3]
                } else if j > 9 {
                    r[0]
                } else {
                    r[1]
                },
            )
        }
    }
    write(&mut im, (w - font::raw_w(t) + 1) / 2, 2, t, 0xf6ead0);
    im
}
/// A thumbstick from above: `mark` is a letter, or empty for a plain one with arrows. `down` for pressing it in.
fn stick(mark: &str, down: bool) -> Img {
    let mut im = face(STEEL, mark);
    let g = ramp(GLOW);
    if down {
        for (x, y) in [(5, 10), (6, 10), (7, 10), (6, 11)] {
            im.set(x, y, g[3])
        }
    } else {
        for (x, y) in [(6, 1), (6, 11), (1, 6), (11, 6)] {
            im.set(x, y, g[3])
        }
    }
    im
}
/// A D-pad, with one of its arms lit if it is that one you press.
fn cross(lit: Option<(i32, i32)>) -> Img {
    let mut im = Img::new(13, H);
    let r = ramp(STEEL);
    im.rect(4, 0, 5, 13, rgb(LINE));
    im.rect(0, 4, 13, 5, rgb(LINE));
    im.rect(5, 1, 3, 11, r[2]);
    im.rect(1, 5, 11, 3, r[2]);
    im.rect(5, 1, 3, 1, r[4]);
    im.rect(1, 5, 4, 1, r[4]);
    im.rect(8, 5, 4, 1, r[4]);
    im.rect(5, 11, 3, 1, r[0]);
    im.set(6, 6, r[0]);
    if let Some((x, y)) = lit {
        im.rect(x, y, 3, 3, rgb(GLOW))
    }
    im
}
/// The little middle buttons.
fn small(kind: &str) -> Img {
    let mut im = Img::new(15, H);
    let r = ramp(STEEL);
    let ink = rgb(0xf6ead0);
    slab(&mut im, 0, 1, 15, 11, 4, |j| {
        if j == 1 {
            r[4]
        } else if j > 8 {
            r[0]
        } else {
            r[1]
        }
    });
    match kind {
        "menu" => {
            for y in [4, 6, 8] {
                im.rect(5, y, 5, 1, ink)
            }
        }
        "plus" | "minus" => {
            im.rect(5, 6, 5, 1, ink);
            if kind == "plus" {
                im.rect(7, 4, 1, 5, ink)
            }
        }
        "view" => {
            for (x, y) in [(4, 4), (6, 6)] {
                im.rect(x, y, 5, 4, ink);
                im.rect(x + 1, y + 1, 3, 2, r[1])
            }
        }
        _ => {
            im.rect(7, 4, 1, 1, ink);
            for (x, y) in [(5, 5), (9, 5), (5, 8), (9, 8), (7, 7), (7, 6)] {
                im.set(x, y, ink)
            }
        }
    }
    im
}
fn arrows() -> Img {
    let mut im = Img::new(19, H);
    let r = ramp(IVORY);
    for (x, y) in [(6, 0), (0, 6), (6, 6), (12, 6)] {
        im.rect(x, y, 7, 7, rgb(LINE));
        im.rect(x + 1, y + 1, 5, 5, r[2]);
        im.rect(x + 1, y + 1, 5, 1, r[4]);
        im.rect(x + 1, y + 5, 5, 1, r[1])
    }
    let k = rgb(0x3a2c24);
    for (x, y) in [
        (9, 2),
        (8, 3),
        (9, 3),
        (10, 3),
        (8, 9),
        (9, 9),
        (10, 9),
        (9, 10),
        (3, 8),
        (3, 9),
        (3, 10),
        (2, 9),
        (15, 8),
        (15, 9),
        (15, 10),
        (16, 9),
    ] {
        im.set(x, y, k)
    }
    im
}

/// The pointer a stick moves about.
pub fn pointer() -> Img {
    Img::text(
        &[
            "oo.......",
            "oio......",
            "oiio.....",
            "oiiio....",
            "oiiiio...",
            "oiiiiio..",
            "oiiiiiio.",
            "oiiiioooo",
            "oioiio...",
            "oo.oiio..",
            "...oiio..",
            "....oo...",
        ],
        &[('o', LINE), ('i', 0xf6ead0)],
    )
}
/// The picture for a name. Anything not listed is a key with that written on it.
pub fn icon(name: &str) -> Img {
    match name {
        "mouse" => mouse(0),
        "lmb" => mouse(1),
        "rmb" => mouse(2),
        "wheel" => mouse(3),
        "tap" => track(1),
        "tap2" => track(2),
        "slide" => track(3),
        "pinch" => track(4),
        "tap22" => track(5),
        "xa" => face(0x5c8c4c, "A"),
        "xb" => face(0xa84c40, "B"),
        "xx" => face(0x4c7c94, "X"),
        "xy" => face(0xb88c38, "Y"),
        "da" => face(STEEL, "A"),
        "db" => face(STEEL, "B"),
        "dx" => face(STEEL, "X"),
        "dy" => face(STEEL, "Y"),
        "cross" => face(0x54708c, name),
        "circle" => face(0xa0504c, name),
        "square" => face(0x94647c, name),
        "triangle" => face(0x4c8874, name),
        "LB" | "RB" | "L1" | "R1" => shoulder(name, false),
        "LT" | "RT" | "L2" | "R2" => shoulder(name, true),
        "ls" => stick("L", false),
        "rs" => stick("R", false),
        "l3" => stick("L3", true),
        "r3" => stick("R3", true),
        "ZL" | "ZR" => shoulder(name, true),
        "nl" => shoulder("L", false),
        "nr" => shoulder("R", false),
        "dpad" => cross(None),
        "dpad_up" => cross(Some((5, 1))),
        "dpad_down" => cross(Some((5, 9))),
        "dpad_left" => cross(Some((1, 5))),
        "dpad_right" => cross(Some((9, 5))),
        "menu" | "view" | "share" | "plus" | "minus" => small(name),
        "arrows" => arrows(),
        t => cap(t),
    }
}
