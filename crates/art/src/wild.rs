//! Small wild things that belong to nobody. All are drawn facing right on 24 by 18, feet on row 16.
use crate::canvas::*;

/// The size of a wild animal's picture.
pub const W: i32 = 24;
pub const H: i32 = 18;

/// `f`: 0 and 1 at rest, 2 and 3 on the move.
pub fn beast(kind: &str, coat: u32, f: u32) -> Img {
    let mut im = Img::new(W, H);
    let ink = rgb(0x1c1618);
    let run = f == 2;
    match kind {
        "rabbit" => {
            let b = rgb([0x9a7a58, 0x8a8078, 0xe4e0dc][coat as usize % 3]);
            let (dy, len) = if run { (-2.0, 1.6) } else { (0.0, 0.0) };
            // hind leg, then the body, then the head with both ears
            if run {
                im.thick(6.0, 12.0, 2.5, 14.0, 0.8, tone(b, -0.9));
                im.thick(15.0, 12.0, 18.5, 13.5, 0.7, tone(b, -0.4))
            } else {
                im.ell(7.5, 14.6, 3.2, 1.3, tone(b, -0.7));
                im.rect(14, 14, 2, 2, tone(b, -0.3))
            }
            im.ell(9.6, 12.0 + dy, 4.8 + len, 3.5 - len * 0.5, b);
            im.ell(9.0, 10.6 + dy, 3.4 + len, 1.6, tone(b, 0.8));
            im.ell(4.6 - len, 12.4 + dy, 1.6, 1.5, rgb(0xf4ece0));
            let (hx, hy) = if f == 1 { (15.4, 11.4) } else { (14.6 + len, 8.8 + dy) };
            if run {
                im.thick(hx - 1.0, hy - 1.5, hx - 5.0, hy - 3.6, 0.9, tone(b, -0.4));
                im.thick(hx, hy - 1.5, hx - 4.0, hy - 4.6, 0.8, b)
            } else {
                im.thick(hx - 1.6, hy - 1.5, hx - 2.6, hy - 6.4, 0.8, tone(b, -0.4));
                im.thick(hx + 0.2, hy - 1.5, hx + 0.2, hy - 6.8, 0.8, b);
                im.line(hx as i32, hy as i32 - 5, hx as i32, hy as i32 - 3, rgb(0xd8a090))
            }
            im.ell(hx, hy, 2.7, 2.4, b);
            im.ell(hx - 0.3, hy - 0.9, 1.7, 1.0, tone(b, 0.8));
            im.ell(hx + 1.6, hy + 1.2, 1.1, 0.8, rgb(0xf0e4d4));
            im.set((hx + 0.9) as i32, (hy - 0.3) as i32, ink);
            im.set((hx + 2.7) as i32, (hy + 0.4) as i32, rgb(0xb86a64))
        }
        "squirrel" => {
            let b = rgb([0xb0582c, 0x8a7468][coat as usize % 2]);
            // the tail is most of it
            if run {
                im.thick(8.0, 11.0, 1.5, 8.5, 1.8, tone(b, -0.3));
                im.thick(7.0, 10.2, 2.5, 7.8, 0.9, tone(b, 0.9));
                im.ell(11.5, 11.6, 4.2, 2.2, b);
                im.ell(11.5, 12.8, 3.2, 1.0, rgb(0xf0dcc0));
                im.thick(8.0, 13.0, 5.5, 14.6, 0.7, tone(b, -0.6));
                im.thick(15.0, 13.0, 18.0, 14.4, 0.6, tone(b, -0.6));
                im.ell(16.8, 9.8, 2.3, 2.0, b)
            } else {
                im.thick(6.6, 14.6, 4.6, 7.0, 2.1, tone(b, -0.3));
                im.thick(4.6, 7.0, 7.2, 4.2, 1.8, tone(b, 0.2));
                im.thick(4.6, 12.0, 4.4, 7.4, 0.8, tone(b, 0.9));
                im.ell(10.6, 13.0, 2.8, 2.8, b);
                im.ell(11.9, 12.6, 1.5, 2.2, rgb(0xf0dcc0));
                im.rect(10, 15, 4, 1, tone(b, -0.6));
                let hy = if f == 1 { 9.4 } else { 8.6 };
                im.ell(12.2, hy, 2.5, 2.1, b);
                // an acorn
                im.rect(14, 11 - f as i32, 2, 2, rgb(0xa87838));
                im.rect(14, 11 - f as i32, 2, 1, rgb(0x6a4a30));
                im.rect(12, 11, 2, 1, tone(b, -0.6))
            }
            let (hx, hy) = if run { (16.8, 9.8) } else { (12.2, if f == 1 { 9.4 } else { 8.6 }) };
            im.rect(hx as i32 - 1, hy as i32 - 3, 1, 2, tone(b, -0.4));
            im.rect(hx as i32 + 1, hy as i32 - 3, 1, 2, b);
            im.set(hx as i32 + 1, hy as i32, ink);
            im.set(hx as i32 + 2, hy as i32 + 1, rgb(0x4a2c28))
        }
        "hedgehog" => {
            let b = rgb(0x6c5444);
            if f == 1 {
                // rolled up
                im.ell(11.0, 12.6, 4.6, 3.8, b)
            } else {
                im.ell(16.0, 13.4, 2.6, 1.8, rgb(0xd0ac88));
                im.set(18, 13, ink);
                im.set(16, 12, ink);
                im.ell(10.5, 12.4, 5.4, 3.6, b);
                im.rect(if run { 7 } else { 8 }, 15, 2, 1, rgb(0xa88464));
                im.rect(if run { 15 } else { 14 }, 15, 2, 1, rgb(0xa88464))
            }
            for y in 7..15 {
                for x in 4..17 {
                    if im.get(x, y) == b {
                        im.set(
                            x,
                            y,
                            match (x + y * 2) % 4 {
                                0 => tone(b, 1.5),
                                2 => tone(b, -1.0),
                                _ if y > 13 => tone(b, -0.8),
                                _ => b,
                            },
                        )
                    }
                }
            }
        }
        "frog" => {
            let b = rgb([0x6a9a3c, 0x8a8a3c][coat as usize % 2]);
            if run {
                im.thick(8.0, 11.0, 3.0, 14.0, 0.9, tone(b, -0.7));
                im.thick(14.0, 11.0, 17.0, 13.0, 0.7, tone(b, -0.5));
                im.ell(11.0, 9.8, 4.2, 2.3, b)
            } else {
                im.ell(8.6, 14.2, 3.0, 1.6, tone(b, -0.7));
                im.rect(13, 13, 2, 3, tone(b, -0.5));
                im.ell(11.0, 12.6, 3.8, 2.6, b);
                im.ell(12.8, 13.4, 1.8, if f == 1 { 1.8 } else { 1.2 }, rgb(0xe0dca0))
            }
            let y = if run { 7 } else { 9 };
            im.ell(10.0, y as f32 + 2.4, 2.4, 0.8, tone(b, 0.9));
            im.rect(13, y, 2, 2, tone(b, 0.6));
            im.set(14, y, ink)
        }
        "crab" => {
            let b = rgb(0xc85a38);
            im.ell(11.5, 13.0, 4.0, 2.3, b);
            im.ell(10.8, 12.2, 2.6, 1.0, tone(b, 0.9));
            for k in 0..3 {
                let u = (k + f as i32) % 2;
                im.rect(6 + k - 1, 14 + u, 1, 2 - u, tone(b, -0.7));
                im.rect(15 + k, 14 + u, 1, 2 - u, tone(b, -0.7))
            }
            let up = (f == 1) as i32 * 2;
            im.rect(5, 9 - up, 3, 3, tone(b, 0.2));
            im.rect(16, 9, 3, 3, tone(b, 0.2));
            im.set(6, 9 - up, 0);
            im.set(17, 9, 0);
            im.rect(10, 9, 1, 2, tone(b, -0.4));
            im.rect(13, 9, 1, 2, tone(b, -0.4));
            im.set(10, 9, ink);
            im.set(13, 9, ink)
        }
        "duck" => {
            // on the water: nothing below the waterline
            let (b, h) = [(0x9a8878, 0x3a6a50), (0x8a6a4a, 0x7a5c40)][coat as usize % 2];
            let (b, h) = (rgb(b), rgb(h));
            im.thick(5.0, 11.0, 3.4, 9.6, 1.0, tone(b, -0.5));
            im.ell(10.0, 12.4, 5.6, 2.9, b);
            im.ell(9.0, 11.6, 3.6, 1.7, tone(b, -0.6));
            im.line(6, 11, 11, 11, tone(b, 0.9));
            im.ell(14.2, 11.8, 1.8, 2.0, tone(if coat % 2 == 0 { rgb(0x7a4a34) } else { b }, 0.2));
            if f == 1 {
                // looking for something under the surface
                im.ell(16.6, 13.0, 1.8, 1.8, h)
            } else {
                im.thick(14.6, 11.0, 15.0, 8.0, 1.2, h);
                im.ell(15.4, 7.2, 2.2, 2.0, h);
                im.set(16, 6, 0xffff_ffff);
                im.rect(18, 7, 2, 1, rgb(0xd8a040));
                if coat % 2 == 0 {
                    im.rect(14, 10, 3, 1, rgb(0xf0ece4))
                }
            }
            for y in 15..H {
                for x in 0..W {
                    im.set(x, y, 0)
                }
            }
        }
        _ => {}
    }
    im.outline();
    im
}

/// A bird on the wing, seen from the side and a little above; `f` 0..3 up, level, down, level. Facing right, middle at 12, 9.
pub fn flier(kind: &str, f: u32) -> Img {
    let mut im = Img::new(W, H);
    // colour, belly, half length, wing length
    let (b, under, l, wing) = match kind {
        "goose" => (0x7c7064, 0xd8d0c4, 5.0, 7.0),
        "gull" => (0xb4bcc0, 0xf4f4f0, 4.2, 8.0),
        "crow" => (0x34343c, 0x44444c, 4.0, 6.5),
        "swallow" => (0x3c5470, 0xe8d8c4, 3.0, 5.5),
        "owl" => (0x9a7c58, 0xe4d4b8, 4.0, 8.0),
        "bat" => (0x4a3c3c, 0x5c4a48, 2.0, 5.0),
        "finch" => (0x8a8040, 0xe0c060, 2.8, 4.0),
        "robin" => (0x7a6450, 0xc8683c, 2.8, 4.0),
        _ => (0x54707c, 0xe0d4bc, 2.8, 4.0),
    };
    let (b, u) = (rgb(b), rgb(under));
    if kind == "bat" {
        // seen from below, both wings at once
        let up = [-3, 0, 2, 0][f as usize % 4];
        im.ell(11.5, 9.5, 1.4, 2.2, b);
        im.set(10, 7, b);
        im.set(13, 7, b);
        for s in [-1.0, 1.0] {
            let y = 9.0 + up as f32;
            im.poly(
                &[
                    (11.5 + s, 8.0),
                    (11.5 + s, 11.0),
                    (11.5 + s * 4.0, 10.6 + up as f32 * 0.5),
                    (11.5 + s * 7.5, y + 2.0),
                    (11.5 + s * 5.5, y - 1.4),
                ],
                u,
            )
        }
        im.outline();
        return im;
    }
    let (cx, cy) = (12.0, 9.0);
    let lift = [-1.0, -0.25, 0.75, -0.1][f as usize % 4];
    let tip = (cx - 2.5, cy + lift * wing);
    let dark = tone(b, -0.8);
    // the far wing, the body, the near wing over it
    if kind != "owl" {
        im.poly(&[(cx - 0.5, cy), (cx + 2.5, cy), (tip.0 + 3.0, tip.1 + 0.8)], dark)
    }
    match kind {
        "swallow" => {
            im.line(9, 9, 5, 7, b);
            im.line(9, 9, 5, 10, b)
        }
        _ => im.poly(
            &[(cx - l + 1.0, cy - 0.8), (cx - l - 2.0, cy - 0.8), (cx - l - 2.0, cy + 1.0), (cx - l + 1.0, cy + 0.8)],
            dark,
        ),
    }
    im.ell(cx, cy, l, 1.7, b);
    im.ell(cx + 0.4, cy + 0.8, l * 0.75, 0.9, u);
    let hx = cx + l;
    if kind == "goose" {
        im.thick(hx - 0.5, cy - 0.4, hx + 3.0, cy - 0.8, 0.7, tone(b, -1.4));
        im.set(hx as i32 + 4, 8, rgb(0x2c2624))
    } else {
        im.ell(
            hx,
            cy - 0.6,
            if kind == "owl" { 2.0 } else { 1.4 },
            if kind == "owl" { 1.8 } else { 1.3 },
            if kind == "gull" { u } else { b },
        );
        im.set(hx as i32, 8, rgb(0x1c1618));
        if kind != "bat" {
            let c = if kind == "crow" { 0x24242c } else { 0xd8a040 };
            im.set(hx as i32 + if kind == "owl" { 2 } else { 1 }, if kind == "owl" { 9 } else { 8 }, rgb(c))
        }
    }
    im.poly(&[(cx - 2.8, cy - 0.4), (cx + 1.8, cy - 0.4), (tip.0 + 0.6, tip.1), (tip.0 - 1.4, tip.1)], tone(b, 0.35));
    im.line(
        tip.0 as i32 - 1,
        tip.1.round() as i32,
        tip.0 as i32,
        tip.1.round() as i32,
        if kind == "gull" { rgb(0x3c4044) } else { dark },
    );
    im.outline();
    im
}

/// A leaf or a petal turning over as it falls: `kind` 0 autumn leaf, 1 green leaf, 2 petal. 9 by 9, four frames.
pub fn leaf(kind: u32, col: u32, f: u32) -> Img {
    let c = rgb(match kind {
        0 => [0xe06a28, 0xc83c28, 0xf4c040, 0xa85c30, 0xf09030],
        1 => [0x7ab048, 0x5c9438, 0x98c060, 0x6aa040, 0x88b850],
        _ => [0xf8c0d4, 0xfce4ec, 0xf0a0bc, 0xfcd4e0, 0xffffff],
    }[col as usize % 5]);
    let (hi, lo) = (tone(c, 0.9), tone(c, -1.2));
    let px: &[(i32, i32, u32)] = match (kind, f % 4) {
        // a petal is a scrap
        (2, 0) => &[(2, 3, 0), (3, 3, 1), (4, 3, 0), (3, 2, 1), (3, 4, 2)],
        (2, 1 | 3) => &[(2, 3, 0), (3, 3, 1), (4, 4, 2)],
        (2, _) => &[(3, 2, 1), (3, 3, 0), (2, 4, 0), (3, 4, 2)],
        // a leaf has a point, a rib and a stalk
        (_, 0) => &[
            (3, 1, 1),
            (2, 2, 1),
            (3, 2, 0),
            (4, 2, 0),
            (1, 3, 1),
            (2, 3, 0),
            (3, 3, 2),
            (4, 3, 0),
            (5, 3, 2),
            (2, 4, 0),
            (3, 4, 2),
            (4, 4, 2),
            (3, 5, 2),
            (4, 6, 2),
        ],
        (_, 1) => &[(1, 2, 1), (2, 3, 1), (3, 3, 0), (4, 3, 0), (3, 4, 2), (4, 4, 2), (5, 4, 2), (6, 5, 2)],
        (_, 2) => &[
            (5, 1, 1),
            (3, 2, 1),
            (4, 2, 0),
            (5, 2, 0),
            (2, 3, 1),
            (3, 3, 2),
            (4, 3, 0),
            (5, 3, 2),
            (2, 4, 2),
            (3, 4, 0),
            (4, 4, 2),
            (1, 5, 2),
        ],
        _ => &[(5, 2, 1), (4, 3, 1), (3, 3, 0), (2, 4, 0), (3, 4, 2), (1, 5, 2)],
    };
    // leaves get a dark edge, or they are lost over gold grass
    let mut im = Img::new(9, 9);
    let mut lay = |dx: i32, dy: i32, flat: Option<u32>| {
        for &(x, y, t) in px {
            im.set(x + 1 + dx, y + 1 + dy, flat.unwrap_or([c, hi, lo][t as usize]))
        }
    };
    if kind != 2 {
        for (x, y) in [(0, 1), (1, 0), (-1, 0), (0, -1)] {
            lay(x, y, Some(tone(c, -3.2)))
        }
    }
    lay(0, 0, None);
    im
}
