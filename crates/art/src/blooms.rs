//! Flower heads, drawn once and used three times: in the bag, in the field and in the long grass.
use crate::canvas::*;
use std::f32::consts::TAU;

/// Every flower that has a head of its own here.
pub const OWN: [&str; 19] = [
    "hyacinth",
    "ranunculus",
    "rose",
    "zinnia",
    "larkspur",
    "cosmos",
    "rudbeckia",
    "gladiolus",
    "cyclamen",
    "pansy",
    "winter_iris",
    "cowslip",
    "forget_me_not",
    "oxeye",
    "honeysuckle",
    "meadow_saffron",
    "goldenrod",
    "coltsfoot",
    "winter_jasmine",
];
/// Flowers in a tall spike rather than a single head.
pub fn spiked(id: &str) -> bool {
    matches!(id, "hyacinth" | "larkspur" | "gladiolus" | "goldenrod")
}

/// One head with its middle at `x`, `y`; at `s` = 1 it is about twelve pixels across.
pub fn head(im: &mut Img, id: &str, x: f32, y: f32, s: f32, a: u32, b: u32) -> bool {
    let (ra, rb) = (ramp(a), ramp(b));
    let big = s > 0.8;
    let round = |im: &mut Img, n: i32, r: f32, e: (f32, f32), turn: f32, c: &dyn Fn(i32) -> u32| {
        for i in 0..n {
            let t = i as f32 / n as f32 * TAU + turn;
            im.ell(x + t.cos() * r * s, y + t.sin() * r * s * 0.94, (e.0 * s).max(0.7), (e.1 * s).max(0.7), c(i))
        }
    };
    match id {
        "hyacinth" | "larkspur" | "gladiolus" | "goldenrod" => {
            // open at the bottom, still in bud at the tip
            let n = if big { 6 } else { 5 };
            let (top, step) = (y - 5.0 * s, if big { 1.9 } else { 1.5 });
            for k in 0..n {
                let f = (k + 1) as f32 / n as f32;
                let yy = top + k as f32 * step;
                match id {
                    "goldenrod" => {
                        let w = (4.6 * f * s).max(1.0) as i32;
                        im.rect(x as i32 - w, yy as i32 + w / 3, w * 2, 1, ra[if k % 2 == 0 { 3 } else { 2 }]);
                        im.set(x as i32 - w, yy as i32 + w / 3 + 1, ra[1]);
                        im.set(x as i32 + w - 1, yy as i32 + w / 3 + 1, ra[2]);
                        im.set(x as i32, yy as i32, ra[4])
                    }
                    "gladiolus" => {
                        let side = if k % 2 == 0 { -1.0 } else { 1.0 };
                        let w = (2.7 * f * s).max(0.9);
                        im.ball(x + side * 1.5 * s, yy, w, w * 0.85, a);
                        im.set((x + side * 1.5 * s) as i32, yy as i32, rb[3])
                    }
                    _ => {
                        let (w, r) = (2.3 * f * s, (if id == "hyacinth" { 1.9 } else { 1.5 }) * s.max(0.55));
                        for q in [-1.0, 1.0] {
                            im.ball(x + q * w, yy + (q + 1.0) * 0.3, r, r * 0.85, a)
                        }
                        im.set(x as i32, yy as i32 + 1, rb[3])
                    }
                }
            }
        }
        "rose" | "ranunculus" => {
            im.ball(x, y, 5.0 * s, 4.7 * s, a);
            if big {
                // petals folded round each other
                for (r, l, t0) in [(3.9, 1, 0.3f32), (2.4, 0, 2.0), (1.1, 1, 4.0)] {
                    for k in 0..11 {
                        let t = t0 + k as f32 * 0.32;
                        im.set((x + t.cos() * r) as i32, (y + t.sin() * r * 0.9) as i32, ra[l])
                    }
                    for k in 0..6 {
                        let t = t0 + 3.5 + k as f32 * 0.34;
                        im.set((x + t.cos() * r) as i32, (y + t.sin() * r * 0.9) as i32, ra[4])
                    }
                }
                if id == "ranunculus" {
                    im.ell(x, y, 1.3, 1.2, rb[2])
                }
            } else {
                im.set(x as i32, y as i32, if id == "rose" { ra[0] } else { rb[2] });
                im.set(x as i32 - 1, y as i32 - 1, ra[4]);
                im.set(x as i32 + 1, y as i32 + 1, ra[1])
            }
        }
        "zinnia" => {
            round(im, 11, 4.3, (1.6, 1.5), 0.0, &|i| ra[1 + (i % 2) as usize]);
            round(im, 8, 2.5, (1.4, 1.3), 0.4, &|i| ra[2 + (i % 2) as usize]);
            im.ell(x, y, (1.5 * s).max(0.8), (1.4 * s).max(0.8), rb[2]);
            if big {
                im.set(x as i32 - 1, y as i32 - 1, rb[4])
            }
        }
        "cosmos" | "oxeye" | "rudbeckia" | "coltsfoot" => {
            let (n, e, c) = match id {
                "cosmos" => (8, (2.0, 1.9), 1.5),
                "oxeye" => (12, (1.2, 1.2), 2.2),
                "rudbeckia" => (10, (1.5, 1.4), 2.3),
                _ => (16, (0.8, 0.8), 2.0),
            };
            let n = if big { n } else { n.min(9) };
            round(im, n, 4.1, e, 0.2, &|i| ra[2 + (i % 2) as usize]);
            round(im, n, 2.6, e, 0.2, &|i| ra[3 - (i % 2) as usize]);
            im.ball(x, y, (c * s).max(0.9), (c * s * 0.9).max(0.9), b)
        }
        "pansy" => {
            // two petals behind, a face in front
            for q in [-1.0, 1.0] {
                im.ball(x + q * 2.2 * s, y - 2.5 * s, 2.9 * s, 2.7 * s, b)
            }
            for q in [-1.0, 1.0] {
                im.ball(x + q * 2.9 * s, y + 0.8 * s, 2.5 * s, 2.2 * s, a)
            }
            im.ball(x, y + 2.9 * s, 3.1 * s, 2.5 * s, a);
            if big {
                im.ell(x - 1.8, y + 0.8, 1.0, 0.8, rb[1]);
                im.ell(x + 1.8, y + 0.8, 1.0, 0.8, rb[1]);
                im.ell(x, y + 2.4, 1.3, 1.1, rb[1])
            }
            im.set(x as i32, y as i32 + big as i32, rgb(0xf4d860))
        }
        "cyclamen" => {
            // petals thrown back, as if it were in a wind
            for (dx, h, l) in [(-3.4f32, 4.0f32, 1usize), (3.4, 4.0, 1), (-1.4, 5.6, 2), (1.8, 5.2, 3)] {
                im.poly(
                    &[
                        (x - 1.4 * s, y + 2.0 * s),
                        (x + (dx - 1.2) * s, y - h * 0.5 * s),
                        (x + dx * 0.9 * s, y - h * s),
                        (x + (dx + 1.6) * s, y - h * 0.4 * s),
                        (x + 1.4 * s, y + 2.0 * s),
                    ],
                    ra[l],
                )
            }
            im.ell(x, y + 2.2 * s, (1.9 * s).max(0.9), (1.1 * s).max(0.7), rb[3]);
            im.set(x as i32, y as i32 + (2.0 * s) as i32, ra[0])
        }
        "winter_iris" => {
            for q in [-1.0f32, 1.0] {
                im.ell(x + q * 1.5 * s, y - 2.8 * s, (1.3 * s).max(0.7), 2.8 * s, ra[if q < 0.0 { 3 } else { 1 }]);
                im.ell(x + q * 3.2 * s, y + 1.6 * s, 2.2 * s, (1.4 * s).max(0.7), ra[if q < 0.0 { 3 } else { 2 }])
            }
            im.ell(x, y + 2.4 * s, (1.6 * s).max(0.8), 2.5 * s, ra[2]);
            im.rect(x as i32, y as i32 + big as i32, 1, if big { 3 } else { 1 }, rb[3])
        }
        "cowslip" => {
            for (dx, dy) in [(-3.6, 0.4), (3.4, 0.0), (-1.4, 2.4), (1.6, 2.2), (0.0, -1.4)] {
                let (hx, hy) = (x + dx * s, y + dy * s);
                im.ell(hx, hy - 1.6 * s, (1.0 * s).max(0.6), (1.5 * s).max(0.6), rb[3]);
                im.ball(hx, hy + 0.6 * s, (1.7 * s).max(0.9), (1.3 * s).max(0.8), a)
            }
        }
        "forget_me_not" => {
            let at: &[(f32, f32)] = if big {
                &[(-3.4, -1.2), (2.8, -2.4), (0.0, 1.8), (-0.8, -4.4), (4.6, 2.0)]
            } else {
                &[(-2.6, 0.0), (2.6, -1.4), (0.6, 3.4)]
            };
            for &(dx, dy) in at {
                let (hx, hy) = ((x + dx * s) as i32, (y + dy * s) as i32);
                for (i, j, l) in [(0, -1, 3), (-1, 0, 3), (1, 0, 2), (0, 1, 2)] {
                    im.set(hx + i, hy + j, ra[l]);
                    if big {
                        im.set(hx + i * 2, hy + j * 2, ra[l - 1])
                    }
                }
                im.set(hx, hy, rb[3])
            }
        }
        "honeysuckle" => {
            // long trumpets, out from the middle
            for (k, t) in [-2.7f32, -2.0, -1.2, -0.4, 0.5, 2.5].into_iter().enumerate() {
                let (ex, ey) = (x + t.cos() * 5.2 * s, y + t.sin() * 4.8 * s);
                let c = if k % 2 == 0 { rb } else { ra };
                im.line(x as i32, y as i32, ex as i32, ey as i32, c[2]);
                im.rect(ex as i32 - 1, ey as i32, if big { 3 } else { 2 }, 1, ra[3]);
                im.set(ex as i32, ey as i32 - 1, ra[4])
            }
            im.ell(x, y + 0.5, 1.2 * s, 1.1 * s, rb[1])
        }
        "meadow_saffron" => {
            for (dx, l) in [(-2.6f32, 1), (2.6, 1), (-1.1, 3), (1.3, 2)] {
                im.poly(
                    &[
                        (x, y + 4.0 * s),
                        (x + (dx - 1.5) * s, y - 0.6 * s),
                        (x + dx * 1.25 * s, y - 4.6 * s),
                        (x + (dx + 1.5) * s, y - 0.6 * s),
                    ],
                    ra[l],
                )
            }
            im.rect(x as i32, (y - 2.6 * s) as i32, 1, if big { 3 } else { 1 }, rb[3])
        }
        "winter_jasmine" => {
            let at: &[(f32, f32)] = if big { &[(-3.0, 1.6), (2.6, -2.6)] } else { &[(0.0, 0.0)] };
            for &(dx, dy) in at {
                let (hx, hy) = (x + dx * s, y + dy * s);
                for i in 0..6 {
                    let t = i as f32 / 6.0 * TAU;
                    im.ell(hx + t.cos() * 1.9, hy + t.sin() * 1.8, 0.9, 0.9, ra[2 + i % 2])
                }
                im.set(hx as i32, hy as i32, rb[2])
            }
        }
        _ => return false,
    }
    true
}
