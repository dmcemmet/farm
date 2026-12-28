//! 16x16 item icons, one drawing routine per shape, coloured per item.
use crate::canvas::*;
use sim::{data::ItemDef, ItemId};
use std::f32::consts::{FRAC_PI_2, TAU};

mod food;
mod goods;
mod produce;

fn leaf(im: &mut Img, x: f32, y: f32, dx: f32, dy: f32, c: u32) {
    let r = ramp(c);
    im.thick(x, y, x + dx, y + dy, 1.0, r[2]);
    im.thick(x + dx * 0.4, y + dy * 0.4, x + dx * 0.8, y + dy * 0.8, 1.5, r[2]);
    im.line(x as i32, y as i32, (x + dx) as i32, (y + dy) as i32, r[1]);
    im.set((x + dx * 0.7) as i32 - 1, (y + dy * 0.7) as i32 - 1, r[4]);
}
fn gem(im: &mut Img, a: u32) {
    let r = ramp(a);
    im.poly(&[(4.0, 3.0), (12.0, 3.0), (15.0, 7.0), (8.0, 15.0), (1.0, 7.0)], r[2]);
    im.poly(&[(4.0, 3.0), (6.0, 7.0), (1.0, 7.0)], r[3]);
    im.poly(&[(12.0, 3.0), (15.0, 7.0), (10.0, 7.0)], r[1]);
    im.poly(&[(10.0, 7.0), (15.0, 7.0), (8.0, 15.0)], r[1]);
    im.poly(&[(6.0, 7.0), (10.0, 7.0), (8.0, 14.0)], r[3]);
    im.rect(5, 3, 5, 1, r[4]);
    im.set(4, 5, rgb(0xffffff));
    im.set(5, 4, rgb(0xffffff));
}

/// Outline a 16x16 icon that may touch its edges.
pub(crate) fn framed(im: &Img) -> Img {
    let mut o = Img::new(18, 18);
    o.blit(im, 1, 1);
    o.outline();
    o.crop(1, 1, 16, 16)
}

pub fn icon(id: ItemId) -> Img {
    let d = id.def();
    if let Some(im) = crate::loot::blade(&d.shape).or_else(|| crate::loot::charm(&d.shape)) {
        return im;
    }
    let mut im = Img::new(16, 16);
    match d.shape.as_str() {
        "hoe" | "axe" | "pick" | "sword" | "scythe" | "rod" | "can" => return tool(&d.id, 0),
        "chest" | "furnace" | "crock" | "barrel" | "press" | "loom" | "beehouse" | "sprinkler" | "scarecrow" | "torch"
        | "lamppost" | "fence" | "pathtile" | "pot" | "bench" | "statue" => {
            // machines: scale the world sprite down to icon size
            let s = crate::props::machine(&d.id, 0, false);
            let k = (s.w as f32 / 16.0).max(s.h as f32 / 16.0).max(1.0);
            let (ow, oh) = ((16.0 - s.w as f32 / k) / 2.0, 16.0 - s.h as f32 / k);
            for y in 0..16 {
                for x in 0..16 {
                    let c = s.get(((x as f32 - ow) * k).floor() as i32, ((y as f32 - oh) * k).floor() as i32);
                    if c != 0 {
                        im.set(x, y, c)
                    }
                }
            }
            return im;
        }
        _ if produce::draw(d, &mut im) || goods::draw(d, &mut im) || food::draw(d, &mut im) => {}
        _ => im.ball(8.0, 8.0, 6.0, 6.0, d.a),
    }
    framed(&im)
}

pub const TIER_COL: [u32; 6] = [0x9c8c7c, 0xd0783c, 0x7f90ac, 0xe4f0ff, 0xf4c838, 0x60e0d0];
/// Tool icon for a given metal tier. The business end points up and to the right.
pub fn tool(id: &str, tier: u8) -> Img {
    if let Some(b) = crate::loot::blade(id) {
        return b;
    }
    if matches!(id, "hoe" | "axe" | "pick" | "scythe" | "can") {
        return crate::tools::icon(id, tier);
    }
    let mut im = Img::new(16, 16);
    let w = ramp(0xa8703c);
    let m = ramp(TIER_COL[tier.min(5) as usize]);
    match id {
        "sword" => {
            im.line(6, 10, 14, 2, m[3]);
            im.line(5, 9, 13, 1, m[4]);
            im.line(7, 10, 14, 3, m[1]);
            im.line(3, 8, 8, 13, rgb(0xd8a840));
            im.line(4, 8, 8, 12, rgb(0xf8d870));
            im.line(2, 14, 4, 12, w[1]);
            im.line(1, 13, 3, 11, w[2]);
            im.rect(1, 14, 2, 2, rgb(0xd8a840))
        }
        "rod" => {
            im.line(1, 15, 13, 3, w[2]);
            im.line(2, 15, 13, 4, w[1]);
            im.rect(4, 11, 3, 3, m[2]);
            im.line(14, 2, 14, 11, rgb(0xe8f0ff));
            im.rect(13, 11, 3, 3, rgb(0xe84848));
            im.rect(13, 12, 3, 1, rgb(0xffffff))
        }
        _ => {}
    }
    framed(&im)
}
