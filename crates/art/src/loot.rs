//! Things to search in the mine, and the weapons and charms that come out of them.
use crate::canvas::*;
use std::f32::consts::PI;

const METAL: [u32; 5] = [0xb87848, 0x9098a4, 0x8ca070, 0xb05838, 0xd0b878];

/// A miner's pack, a strongbox or an urn. Drawn on 24x26, standing on the bottom edge.
pub fn cache(kind: u32, biome: u32, open: bool) -> Img {
    let b = biome.min(4) as usize;
    let mut im = Img::new(24, 26);
    let m = ramp(METAL[b]);
    match kind {
        1 => {
            // seen from a little above: the lid's top, its front lip, then the box
            let w = ramp([0x7a5238, 0x5c6a6c, 0x5e6040, 0x4c3a38, 0x58606c][b]);
            im.rect(1, 13, 22, 11, w[2]);
            im.rect(1, 13, 22, 1, w[3]);
            im.rect(1, 21, 22, 3, w[1]);
            im.rect(21, 13, 2, 11, w[1]);
            if open {
                im.rect(1, 9, 22, 5, w[0]);
                im.rect(3, 10, 18, 4, rgb(0x241a1c));
                im.rect(1, 2, 22, 7, w[1]);
                im.rect(2, 3, 20, 5, w[2]);
                im.rect(1, 2, 22, 1, m[3]);
                for (x, y, c) in [(6, 11, 0xe8c060u32), (10, 12, 0xf0d888), (14, 11, 0xe8c060), (17, 12, 0xc89838)] {
                    im.rect(x, y, 2, 1, rgb(c))
                }
            } else {
                im.rect(1, 5, 22, 8, w[3]);
                im.rect(1, 5, 22, 1, w[4]);
                im.rect(1, 10, 22, 3, w[2]);
                im.rect(1, 12, 22, 1, w[0]);
                im.rect(21, 6, 2, 6, w[1]);
            }
            for x in [4, 17] {
                if !open {
                    im.rect(x, 5, 3, 8, m[3]);
                    im.rect(x, 5, 3, 1, m[4]);
                    im.rect(x + 2, 6, 1, 7, m[1])
                }
                im.rect(x, 13, 3, 11, m[2]);
                im.rect(x + 2, 13, 1, 11, m[0])
            }
            im.rect(10, 11, 4, 6, m[3]);
            im.rect(10, 11, 4, 1, m[4]);
            im.rect(13, 12, 1, 5, m[1]);
            im.rect(11, 13, 2, 3, rgb(0x2a2022));
        }
        2 => {
            let c = ramp([0xb07050, 0x5c8c90, 0x7c8458, 0x6a4840, 0xb8a888][b]);
            let g = ramp([0xe0c090, 0xd8e4dc, 0xc8b070, 0xe08850, 0x58a8a0][b]);
            let top = if open { 13 } else { 5 };
            for y in top..25 {
                let u = (y as f32 - 14.5) / 10.5;
                let hw = (8.6 * (1.0 - u * u).max(0.0).sqrt()).max(if y < 9 { 4.0 } else { 4.6 }) as i32;
                for x in -hw..=hw {
                    let k = x as f32 / hw as f32;
                    im.set(
                        12 + x,
                        y,
                        c[if k < -0.5 {
                            3
                        } else if k < 0.35 {
                            2
                        } else {
                            1
                        }],
                    )
                }
            }
            for x in 4..20 {
                if im.get(x, 14) >> 24 != 0 {
                    im.set(x, 14, g[2]);
                    if x % 3 == 0 {
                        im.set(x, 16, g[1])
                    }
                    if x % 3 != 1 {
                        im.set(x, 18, g[2])
                    }
                }
            }
            if open {
                im.ell(12.0, 13.0, 7.0, 2.4, rgb(0x2a1e20));
                for x in [6, 10, 11, 15, 17] {
                    im.set(x, 11, c[3]);
                    im.set(x, 12, c[2])
                }
                im.poly(&[(1.0, 25.0), (3.0, 21.0), (6.0, 25.0)], c[2])
            } else {
                im.rect(8, 3, 9, 2, c[3]);
                im.rect(8, 5, 9, 1, c[0]);
                im.ell(12.0, 3.0, 4.6, 1.6, c[4]);
                im.ell(12.0, 3.0, 3.0, 0.9, c[0])
            }
        }
        _ => {
            // a canvas pack with a bedroll, a tin cup and a helmet left on top
            let c = ramp([0x8a7650, 0x5c7480, 0x66784c, 0x84584a, 0x7c7468][b]);
            im.poly(&[(4.0, 11.0), (19.0, 11.0), (21.0, 24.0), (2.0, 24.0)], c[2]);
            im.poly(&[(4.0, 11.0), (8.0, 11.0), (6.0, 24.0), (2.0, 24.0)], c[3]);
            im.poly(&[(17.0, 11.0), (19.0, 11.0), (21.0, 24.0), (18.0, 24.0)], c[1]);
            im.rect(7, 16, 9, 7, c[1]);
            im.rect(7, 16, 9, 2, c[3]);
            im.rect(11, 18, 1, 2, m[4]);
            im.rect(3, 9, 17, 4, rgb(0xa0644c));
            im.rect(3, 9, 17, 1, rgb(0xc88868));
            im.rect(3, 12, 17, 1, rgb(0x6c4038));
            for x in [6, 16] {
                im.rect(x, 9, 1, 5, ramp(0x5a3c2c)[1])
            }
            im.rect(20, 17, 3, 4, rgb(0xb0b4b8));
            im.rect(20, 17, 3, 1, rgb(0xe0e4e4));
            if open {
                im.rect(6, 11, 11, 3, rgb(0x2a2022));
                im.rect(5, 13, 13, 2, c[3])
            } else {
                im.ell(11.5, 7.0, 6.0, 4.4, rgb(0xc89a3c));
                im.rect(4, 7, 15, 2, rgb(0x9c7028));
                im.rect(8, 3, 4, 1, rgb(0xf0d078));
                im.rect(10, 4, 4, 3, rgb(0x5c5450));
                im.rect(11, 5, 2, 1, rgb(0xfff0b0))
            }
        }
    }
    let mut o = Img::new(26, 27);
    o.blit(&im, 1, 1);
    o.outline();
    o
}

/// Weapon icons, blade up and to the right like every other tool.
pub fn blade(id: &str) -> Option<Img> {
    let mut im = Img::new(16, 16);
    let w = ramp(0x8a5a38);
    let grip = |im: &mut Img, x: i32, y: i32, n: i32| {
        for k in 0..n {
            im.set(x + k, y - k, w[3]);
            im.set(x + k + 1, y - k, w[1])
        }
    };
    let edge = |im: &mut Img, x: i32, y: i32, n: i32, c: [u32; 5]| {
        for k in 0..n {
            im.set(x + k, y - k - 1, c[4]);
            im.set(x + k, y - k, c[3]);
            im.set(x + k + 1, y - k, c[1])
        }
    };
    let haft = |im: &mut Img, c: [u32; 5]| {
        im.line(2, 14, 11, 5, c[2]);
        im.line(3, 14, 12, 5, c[1]);
        im.line(2, 13, 10, 5, c[3])
    };
    match id {
        "canary_knife" => {
            let m = ramp(0xb8c0c8);
            edge(&mut im, 6, 9, 6, m);
            im.line(4, 8, 8, 12, rgb(0xe8c048));
            grip(&mut im, 2, 13, 3);
            im.rect(1, 13, 2, 2, rgb(0xe8c048))
        }
        "pit_hammer" => {
            haft(&mut im, w);
            im.poly(&[(6.0, 4.0), (10.0, 0.0), (15.0, 6.0), (11.0, 10.0)], ramp(0x808890)[2]);
            im.line(6, 4, 10, 0, ramp(0x808890)[4]);
            im.line(11, 10, 15, 6, ramp(0x808890)[0]);
            im.line(12, 9, 14, 7, ramp(0x808890)[1])
        }
        "wreck_cutlass" => {
            let m = ramp(0x9cb4b4);
            for k in 0..11 {
                let t = k as f32 / 10.0;
                let (x, y) = (5.0 + t * 8.0 + (t * PI).sin() * 1.6, 11.0 - t * 9.5 + (t * PI).sin() * 1.6);
                im.ell(x, y, 1.5, 1.5, m[2]);
                im.set(x as i32 - 1, y as i32 - 1, m[4])
            }
            im.ell(4.5, 11.5, 2.8, 2.2, rgb(0xc89a48));
            im.set(3, 10, rgb(0xf0d080));
            grip(&mut im, 1, 14, 3)
        }
        "kedge_anchor" => {
            let m = ramp(0x687880);
            haft(&mut im, m);
            im.line(7, 2, 14, 9, m[2]);
            im.line(7, 3, 13, 9, m[1]);
            im.poly(&[(5.0, 1.0), (9.0, 2.0), (6.0, 5.0)], m[3]);
            im.poly(&[(15.0, 11.0), (14.0, 7.0), (11.0, 10.0)], m[2]);
            im.ell(2.5, 13.5, 2.0, 2.0, rgb(0xb8864c));
            im.set(2, 13, 0)
        }
        "thornblade" => {
            let m = ramp(0x78a058);
            edge(&mut im, 5, 10, 9, m);
            for (x, y) in [(6, 7), (9, 4), (10, 9), (13, 6)] {
                im.set(x, y, m[4]);
                im.set(x, y + 1, m[2])
            }
            im.line(3, 9, 7, 13, ramp(0x6a4830)[3]);
            grip(&mut im, 1, 14, 3)
        }
        "root_maul" => {
            haft(&mut im, ramp(0x6a4c34));
            im.ball(10.5, 5.0, 4.6, 4.4, 0x8a6844);
            for (x, y) in [(8, 3), (11, 2), (13, 5), (9, 7)] {
                im.set(x, y, rgb(0x9cb860));
                im.set(x + 1, y + 1, rgb(0x5c4028))
            }
        }
        "ember_brand" => {
            let m = ramp(0xd06838);
            edge(&mut im, 5, 10, 10, m);
            for k in (1..9).step_by(2) {
                im.set(6 + k, 9 - k, rgb(0xffe08c))
            }
            im.line(3, 8, 8, 13, rgb(0x4c4048));
            im.line(4, 8, 8, 12, rgb(0x786870));
            grip(&mut im, 1, 14, 3)
        }
        "slag_cleaver" => {
            haft(&mut im, ramp(0x5a4844));
            let m = ramp(0x6c6064);
            im.poly(&[(5.0, 7.0), (10.0, 1.0), (15.0, 2.0), (15.0, 6.0), (10.0, 11.0)], m[2]);
            im.line(5, 7, 10, 1, rgb(0xf0a050));
            im.line(6, 7, 10, 2, rgb(0xb85030));
            im.line(11, 10, 15, 6, m[0]);
            im.set(12, 4, m[4]);
            im.set(11, 5, m[4])
        }
        "night_glass" => {
            let m = ramp(0x40565c);
            edge(&mut im, 6, 9, 8, m);
            im.line(8, 6, 12, 2, rgb(0x9cd8d0));
            im.line(4, 8, 8, 12, rgb(0xa8b0b0));
            grip(&mut im, 2, 13, 3);
            im.rect(1, 13, 2, 2, rgb(0x9cd8d0))
        }
        "keepers_glaive" => {
            haft(&mut im, ramp(0x7c5c3c));
            let m = ramp(0xe0c070);
            im.poly(&[(8.0, 7.0), (9.0, 2.0), (15.0, 0.0), (13.0, 6.0), (10.0, 9.0)], m[2]);
            im.line(9, 2, 15, 0, m[4]);
            im.line(10, 8, 13, 5, m[0]);
            im.line(10, 5, 13, 2, rgb(0xfff6d0));
            im.line(6, 7, 9, 10, rgb(0x5c8c88))
        }
        _ => return None,
    }
    let mut o = Img::new(18, 18);
    o.blit(&im, 1, 1);
    o.outline();
    Some(o.crop(1, 1, 16, 16))
}

pub fn charm(id: &str) -> Option<Img> {
    let mut im = Img::new(16, 16);
    let cord = |im: &mut Img| {
        im.line(4, 5, 5, 2, rgb(0x7a5a40));
        im.line(5, 2, 10, 2, rgb(0x9c7850));
        im.line(10, 2, 11, 5, rgb(0x7a5a40))
    };
    match id {
        "canary_feather" => {
            let c = ramp(0xe8c040);
            cord(&mut im);
            im.poly(&[(5.0, 6.0), (10.0, 5.0), (12.0, 9.0), (8.0, 15.0), (5.0, 11.0)], c[2]);
            im.line(8, 5, 8, 14, c[4]);
            im.line(6, 7, 7, 12, c[3]);
            im.line(11, 8, 9, 13, c[1])
        }
        "limpet_ring" => {
            let c = ramp(0x88a8a4);
            im.ell(8.0, 10.5, 5.0, 4.4, c[2]);
            for y in 8..14 {
                for x in 5..11 {
                    if (x as f32 - 7.5).powi(2) / 7.0 + (y as f32 - 10.8).powi(2) / 5.5 < 1.0 {
                        let k = (y * im.w + x) as usize;
                        im.px[k] = 0
                    }
                }
            }
            im.poly(&[(4.0, 7.0), (8.0, 1.0), (12.0, 7.0)], rgb(0xd0b898));
            im.line(8, 1, 6, 6, rgb(0xf0e4cc));
            im.line(8, 2, 10, 6, rgb(0xa08868))
        }
        "root_knot" => {
            let c = ramp(0x8a6844);
            cord(&mut im);
            for (x, y, a, b) in [(8.0, 9.0, 4.6, 3.0), (8.0, 9.5, 2.8, 4.8)] {
                im.ell(x, y, a, b, c[2])
            }
            im.ell(8.0, 9.4, 1.6, 1.8, c[0]);
            im.line(4, 8, 7, 6, c[4]);
            im.line(9, 12, 11, 10, c[1]);
            im.rect(10, 5, 2, 2, rgb(0x90b458))
        }
        "cinder_bead" => {
            cord(&mut im);
            im.ball(8.0, 9.5, 4.6, 4.6, 0xc04828);
            im.rect(7, 7, 2, 2, rgb(0xffd080));
            im.set(6, 9, rgb(0xf09048));
            im.rect(7, 12, 3, 1, rgb(0xf09048))
        }
        "keepers_lens" => {
            let g = ramp(0xd0a848);
            im.ell(8.0, 7.0, 6.0, 6.0, g[2]);
            im.ell(8.0, 7.0, 4.4, 4.4, rgb(0x9cd0c8));
            im.line(6, 9, 10, 4, rgb(0xe8fff4));
            im.line(3, 5, 6, 2, g[4]);
            im.rect(7, 13, 2, 3, g[1])
        }
        _ => return None,
    }
    let mut o = Img::new(18, 18);
    o.blit(&im, 1, 1);
    o.outline();
    Some(o.crop(1, 1, 16, 16))
}
