//! Whatever is worn on the head.
use super::*;

/// Whatever is on the head, seen from any side. It is drawn over the hair.
pub(super) fn wear(hd: &mut Img, l: &Look, dir: Dir, hx: i32, hy: i32) {
    let has = |s: &str| l.has(s);
    let accent = ramp(0xd84c48);
    let (side, back) = (dir == Dir::Right, dir == Dir::Up);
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
        brimmed(hd, 0xe4c064, 11, 5, 6, 0xb84c40);
        for x in (hx - 8..hx + 9).step_by(3) {
            hd.set(x, hy + 2, rgb(0xc09a48))
        }
    }
    if has("hat_top") {
        brimmed(hd, 0x3c3e42, 9, 9, 6, 0xa04a40)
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
    if has("hat_knit") {
        // a watch cap, rolled up at the edge, with the ribs showing
        let r = ramp(0x7c4a3a);
        for y in -4..3 {
            let roll = y >= 0;
            let i = match y {
                -4 => 4,
                -3 => 2,
                -2 => 1,
                _ => 0,
            };
            for x in -8 + i..8 - i {
                let k: usize = if x > 3 {
                    1
                } else if x < -5 || y == -4 {
                    3
                } else {
                    2
                };
                let k = if roll && y == 0 { k + 1 } else { k };
                let rib = (x + 8) % 3 == 2 && y > -4;
                hd.set(hx + x, hy + y, if rib { mix(r[k], r[0], if roll { 0.55 } else { 0.3 }) } else { r[k] })
            }
        }
        hd.rect(hx - 8, hy + 2, 16, 1, r[1])
    }
    if let Some(w) = &l.warm {
        let (r, t, k) = (ramp(w.wool), ramp(w.trim), ramp(w.coat));
        let shade = |x: i32| -> usize {
            if x > 3 {
                1
            } else if x < -5 {
                3
            } else {
                2
            }
        };
        if has("hat_wool") {
            // knitted, with a band in the colour of the coat and a bobble on it
            for y in -5..3 {
                let i = [4, 2, 1, 1, 0, 0, 0, 0][(y + 5) as usize];
                for x in -8 + i..8 - i {
                    let s = shade(x);
                    let rib = (x + 8) % 3 == 2;
                    let c = match y {
                        0.. => mix(t[s], t[0], if rib { 0.35 } else { 0.0 }),
                        -2 => k[s + 1],
                        _ => mix(r[s], r[0], if rib { 0.25 } else { 0.0 }),
                    };
                    hd.set(hx + x, hy + y, c)
                }
            }
            hd.rect(hx - 8, hy + 2, 16, 1, t[1]);
            hd.rect(hx - 2, hy - 8, 4, 3, t[3]);
            hd.rect(hx - 1, hy - 9, 2, 1, t[3]);
            hd.rect(hx + 1, hy - 8, 1, 3, t[2]);
            hd.set(hx - 1, hy - 7, t[4])
        }
        if has("hat_fur") {
            // cloth on top, and fur turned up at the front and down over the ears
            for y in -6..-1 {
                let i = [3, 1, 1, 0, 0][(y + 6) as usize];
                for x in -7 + i..7 - i {
                    hd.set(hx + x, hy + y, k[shade(x)])
                }
            }
            let fur = |hd: &mut Img, x: i32, y: i32| {
                let s = shade(x);
                hd.set(hx + x, hy + y, if hash(x, y, 77) % 3 == 0 { t[s + 1] } else { t[s] })
            };
            for y in -1..3 {
                for x in -8 - (y > 0) as i32..8 + (y > 0) as i32 {
                    fur(hd, x, y)
                }
            }
            for y in 3..8 {
                for x in if side {
                    -4 + (y == 7) as i32..0
                } else if back {
                    -8..8
                } else {
                    -9 + (y == 7) as i32..-7
                } {
                    if !(back && y > 4) {
                        fur(hd, x, y)
                    }
                }
                if !side && !back {
                    for x in 7..9 - (y == 7) as i32 {
                        fur(hd, x, y)
                    }
                }
            }
        }
        if has("muffs") {
            if side {
                hd.rect(hx - 2, hy - 2, 2, 8, k[1]);
                for (y, w) in [(0, 2), (1, 4), (2, 4), (3, 4), (4, 2)] {
                    hd.rect(hx - 1 - w / 2, hy + 5 + y, w, 1, r[if y < 2 { 3 } else { 2 }])
                }
            } else {
                hd.rect(hx - 5, hy - 2, 10, 1, k[2]);
                for (x, y) in [(-7, -1), (6, -1), (-8, 0), (7, 0), (-9, 1), (8, 1)] {
                    hd.rect(hx + x, hy + y, 1, if y == 1 { 4 } else { 2 }, k[1])
                }
                for x in [-10, 7] {
                    hd.rect(hx + x, hy + 5, 3, 5, r[2]);
                    hd.rect(hx + x, hy + 5, 2, 2, r[3]);
                    hd.rect(hx + x + 2, hy + 8, 1, 2, r[1])
                }
            }
        }
        if has("hat_hood") {
            for y in -4..12 {
                let i = [4, 2, 1, 0][(y + 4).min(3) as usize];
                // and it falls in towards the shoulders
                let i = if side || back { i + (y - 8).max(0) } else { i };
                for x in -9 + i..9 - i {
                    let face = if back {
                        false
                    } else if side {
                        y > 1 && x > -2
                    } else {
                        y > 1 && (-6..6).contains(&x)
                    };
                    let rim = !back
                        && if side {
                            x == -2 && y > 0 || y == 1 && x > -3
                        } else {
                            (x == -7 || x == 6) && y > 0 || y == 1 && (-7..7).contains(&x)
                        };
                    if face && !rim {
                        continue;
                    }
                    hd.set(hx + x, hy + y, if rim { t[2 + (x < 0) as usize] } else { k[shade(x)] })
                }
            }
        }
    }
    if has("hat_post") {
        let r = ramp(0x3f5a6a);
        hd.rect(hx - 6, hy - 4, 12, 1, r[3]);
        hd.rect(hx - 7, hy - 3, 14, 3, r[2]);
        hd.rect(hx + 4, hy - 3, 3, 3, r[1]);
        hd.rect(hx - 7, hy, 14, 2, rgb(0x9a4034));
        hd.rect(hx + 4, hy, 3, 2, rgb(0x7a3028));
        if !back {
            let o = if side { 3 } else { 0 };
            hd.rect(hx - 6 + o, hy + 2, 12, 1, rgb(0x2a2c30));
            hd.rect(hx - 5 + o, hy + 3, 10, 1, rgb(0x43464c));
            hd.rect(hx - 1 + o, hy - 2, 2, 3, rgb(0xf0bc40))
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
    if has("circlet") {
        // a thin gold crown with a green stone, and it never sits quite straight
        let gold = ramp(0xe0b048);
        for x in -8..8 {
            let y = hy + 1 + (x < -5) as i32 + (x > 4) as i32 - back as i32 + (x > 0 && !back) as i32;
            if hd.on(hx + x, y) {
                hd.set(hx + x, y, if x > 3 { gold[2] } else { gold[4] });
                hd.set(hx + x, y + 1, gold[1]);
                if x.rem_euclid(4) == 1 {
                    hd.set(hx + x, y - 1, gold[3]);
                    hd.set(hx + x, y - 2, gold[4])
                }
            }
        }
        if !back {
            let at = if side { hx + 4 } else { hx - 1 };
            hd.rect(at, hy, 2, 2, rgb(0x58c890));
            hd.set(at, hy, rgb(0xc8f8dc))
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
}
