//! What stands on the village's small greens: the herb garden's beds, hives and sundial, and the bowls on the court.
use super::*;

pub(super) fn draw(ask: &Ask) -> Option<Img> {
    let &Ask { kind, var, season, .. } = ask;
    let snowy = season == 3;
    let mut im;
    match kind {
        // a raised bed of low, clipped herbs, a different one in each
        "herbbed" => {
            im = Img::new(50, 24);
            beam(&mut im, 1, 13, 48, 10, 0x9a6c44);
            im.rect(3, 11, 44, 9, rgb(0x5e4030));
            let (leaf, bloom) =
                [(0x8aa07c, 0xf0ead4), (0x5c9048, 0xe8c050), (0x7c9468, 0xd89090), (0x4f8850, 0xf4f0e4)][var as usize % 4];
            let leaf = [leaf, leaf, mix(rgb(leaf), rgb(0xa08848), 0.5), mix(rgb(leaf), rgb(0x8c9890), 0.6)][season];
            let g = ramp(leaf);
            for k in 0..5 {
                let (cx, cy) = (7.0 + k as f32 * 9.0, 11.0 + (k % 2) as f32);
                for y in 0..20 {
                    for x in 0..50 {
                        let (dx, dy) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - cy);
                        let d = ((dx / 5.0).powi(2) + (dy / 6.0).powi(2)).sqrt() + (hf(x / 2, y / 2, 7 + k) - 0.5) * 0.3;
                        if d < 1.0 {
                            let l = 2.4 - dx * 0.16 - dy * 0.26 + (hf(x, y, 11) - 0.5) * 1.8;
                            im.set(x, y, g[l.clamp(0.0, 4.0) as usize])
                        }
                    }
                }
                if season < 2 {
                    for n in 0..5 {
                        let (x, y) = (
                            cx as i32 - 4 + (hash(n, k as i32, 5) % 8) as i32,
                            cy as i32 - 5 + (hash(n, k as i32, 6) % 6) as i32,
                        );
                        im.rect(x, y, 2, 1, rgb(bloom));
                        im.set(x, y + 1, tone(rgb(bloom), -1.0))
                    }
                } else if snowy {
                    im.rect(cx as i32 - 3, cy as i32 - 5, 6, 2, rgb(0xeef4fa))
                }
            }
        }
        // two straw skeps on a plank
        "hives" => {
            im = Img::new(34, 30);
            beam(&mut im, 1, 21, 32, 4, 0x8a6444);
            for x in [4, 26] {
                im.rect(x, 25, 3, 4, rgb(0x5e4230))
            }
            for cx in [9i32, 24] {
                for y in 4..22 {
                    let t = (y - 4) as f32 / 17.0;
                    let half = 6.8 * (1.0 - (1.0 - t).powf(2.6)).sqrt();
                    for x in -7..=7 {
                        if (x as f32).abs() <= half {
                            let l = 0.6 - x as f32 * 0.16 - if y % 3 == 0 { 1.4 } else { 0.0 } + (hf(cx + x, y, 3) - 0.5) * 0.7;
                            im.set(cx + x, y, tone(rgb(0xc8a058), l))
                        }
                    }
                }
                im.rect(cx - 1, 18, 3, 3, rgb(0x33231c));
                if snowy {
                    im.ell(cx as f32 + 0.5, 6.0, 4.0, 2.2, rgb(0xf0f6fc))
                }
            }
        }
        "sundial" => {
            im = Img::new(20, 26);
            let s = rgb(0xa49e92);
            let rough = |x: i32, y: i32| (hash(x / 2, y / 2, 9) % 7) as f32 * 0.12 - 0.36;
            for k in (0..3).rev() {
                im.ell_with(10.0, 21.0 + k as f32, 7.0, 2.8, |dx, _, x, y| {
                    tone(s, if k == 0 { 0.9 } else { -1.0 } - dx * 0.8 + rough(x, y))
                })
            }
            for y in 9..21 {
                for x in 7..13 {
                    im.set(x, y, tone(s, 0.8 - (x - 7) as f32 * 0.42 + rough(x, y)))
                }
            }
            for k in (0..3).rev() {
                im.ell_with(10.0, 7.0 + k as f32, 8.0, 3.6, |dx, _, x, y| {
                    tone(s, if k == 0 { 1.4 } else { -1.0 } - dx * 0.5 + rough(x, y))
                })
            }
            if snowy {
                im.ell(10.0, 6.6, 6.8, 2.6, rgb(0xf0f6fc))
            } else {
                for (x, y) in [(4, 7), (6, 5), (10, 4), (14, 5), (16, 7), (6, 9), (14, 9)] {
                    im.set(x, y, tone(s, -2.2))
                }
                im.line(10, 7, 14, 8, tone(s, -1.6))
            }
            for j in 0..6 {
                im.rect(10, 2 + j, 1 + j / 2, 1, rgb(if j < 2 { 0xd8b060 } else { 0xa87c3c }))
            }
        }
        // a game somebody means to come back to
        "boules" => {
            im = Img::new(34, 14);
            for (x, y, c) in [(5.0, 8.0, 0xa4b0b4), (13.0, 4.0, 0xa4b0b4), (18.0, 10.0, 0x8c5438), (28.0, 6.0, 0x8c5438)] {
                im.ball(x, y, 3.6, 3.4, c)
            }
            im.ball(21.0, 4.5, 2.0, 1.9, 0xc85c44)
        }
        _ => return None,
    }
    im.outline();
    Some(im)
}
