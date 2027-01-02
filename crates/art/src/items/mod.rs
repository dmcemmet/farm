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
    // moved over if that keeps the whole line, and otherwise the outermost dots become the line
    let used = |x0: i32, y0: i32, w: i32, h: i32| (0..w * h).any(|i| o.on(x0 + i % w, y0 + i / w));
    let slide = |a: bool, b: bool, spare_a: bool, spare_b: bool| match (a, b) {
        (true, false) if spare_b => 0,
        (false, true) if spare_a => 2,
        _ => 1,
    };
    let x = slide(used(0, 0, 1, 18), used(17, 0, 1, 18), !used(1, 0, 1, 18), !used(16, 0, 1, 18));
    let y = slide(used(0, 0, 18, 1), used(0, 17, 18, 1), !used(0, 1, 18, 1), !used(0, 16, 18, 1));
    sealed(o.crop(x, y, 16, 16))
}
/// Whatever reaches the edge of an icon is dark there.
fn sealed(mut im: Img) -> Img {
    for y in 0..im.h {
        for x in 0..im.w {
            let c = im.get(x, y);
            if (x == 0 || y == 0 || x == im.w - 1 || y == im.h - 1) && im.on(x, y) && luma(c) > 80 {
                im.set(x, y, ink(c))
            }
        }
    }
    im
}

/// An item's icon, from its shape and its two colours.
pub fn icon(id: ItemId) -> Img {
    let d = id.def();
    if let Some(w) = sim::wear::wear(&d.id) {
        return sealed(crate::armour::icon(w));
    }
    if let Some(im) = crate::loot::blade(&d.shape).or_else(|| crate::loot::charm(&d.shape)) {
        return sealed(im);
    }
    let mut im = Img::new(16, 16);
    match d.shape.as_str() {
        "hoe" | "axe" | "pick" | "sword" | "scythe" | "rod" | "can" | "net" => return tool(&d.id, 0),
        "chest" | "furnace" | "anvil" | "crock" | "barrel" | "press" | "loom" | "beehouse" | "sprinkler" | "scarecrow"
        | "torch" | "lamppost" | "fence" | "pathtile" | "pot" | "bench" | "statue" | "garden" => {
            // the thing itself, made small, with a line of its own
            let t = shrunk(&crate::props::machine(&d.id, 0, false), 14.0);
            im.blit(&t, (16 - t.w) / 2, 16 - t.h);
            return im;
        }
        _ if produce::draw(d, &mut im)
            || goods::draw(d, &mut im)
            || food::draw(d, &mut im)
            || crate::insects::icon(d, &mut im) => {}
        _ => im.ball(8.0, 8.0, 6.0, 6.0, d.a),
    }
    framed(&im)
}

/// The colour of each metal that tools are made of.
pub const TIER_COL: [u32; 6] = [0x9c8c7c, 0xd0783c, 0x7f90ac, 0xe4f0ff, 0xf4c838, 0x60e0d0];
/// Tool icon for a given metal tier. The business end points up and to the right.
pub fn tool(id: &str, tier: u8) -> Img {
    if let Some(b) = crate::loot::blade(id) {
        return sealed(b);
    }
    if matches!(id, "hoe" | "axe" | "pick" | "scythe" | "can" | "net") {
        return sealed(crate::tools::icon(id, tier));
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

/// The same thing lying on the ground: about two thirds the size, with a line round it of its own.
pub fn small(id: ItemId) -> Img {
    shrunk(&icon(id), 9.0)
}
/// Made to fit a square of `to` dots, and outlined afresh.
fn shrunk(im: &Img, to: f32) -> Img {
    // the icon without its outline, unless it is too thin to have anything inside one
    let bare = |x: i32, y: i32| {
        let c = im.get(x, y);
        let edge = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|d| im.get(x + d.0, y + d.1) >> 24 == 0);
        if c >> 24 < 128 || edge && luma(c) < 80 {
            0
        } else {
            c
        }
    };
    let spots = || (0..im.h).flat_map(|y| (0..im.w).map(move |x| (x, y)));
    let thin = spots().filter(|p| bare(p.0, p.1) != 0).count() * 4 < spots().filter(|p| im.get(p.0, p.1) != 0).count();
    let inner = |x: i32, y: i32| if thin { im.get(x, y) } else { bare(x, y) };
    let all: Vec<(i32, i32)> = spots().filter(|p| inner(p.0, p.1) != 0).collect();
    let (Some(l), Some(r)) = (all.iter().map(|p| p.0).min(), all.iter().map(|p| p.0).max()) else { return im.clone() };
    let (t, b) = (all.iter().map(|p| p.1).min().unwrap(), all.iter().map(|p| p.1).max().unwrap());
    let (w, h) = (r - l + 1, b - t + 1);
    let k = (w.max(h) as f32 / to).max(1.0);
    let (nw, nh) = (((w as f32 / k).round() as i32).max(2), ((h as f32 / k).round() as i32).max(2));
    let mut o = Img::new(nw + 2, nh + 2);
    for y in 0..nh {
        for x in 0..nw {
            let at = |f: f32, g: f32| {
                inner(l + ((x as f32 + f) / nw as f32 * w as f32) as i32, t + ((y as f32 + g) / nh as f32 * h as f32) as i32)
            };
            // whichever colour covers most of this spot
            let c: Vec<u32> =
                [(0.5, 0.5), (0.25, 0.25), (0.75, 0.25), (0.25, 0.75), (0.75, 0.75)].iter().map(|p| at(p.0, p.1)).collect();
            let best = *c.iter().max_by_key(|a| c.iter().filter(|b| b == a).count() * 2 + (**a == c[0]) as usize).unwrap();
            if best != 0 {
                o.set(x + 1, y + 1, best)
            }
        }
    }
    o.outline();
    o
}
fn luma(c: u32) -> u32 {
    ((c >> 16 & 255) * 3 + (c >> 8 & 255) * 6 + (c & 255)) / 10
}
