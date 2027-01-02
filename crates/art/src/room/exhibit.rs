//! The museum's cases, one to a set, with everything in them that has been given.
use super::*;
use sim::museum::{CASE, SETS};

/// How tall a case is drawn.
const TALL: i32 = 38;

/// A set's case. `var` is its place in `SETS`, and then a bit for each thing that's in it: see `World::on_show`.
pub(super) fn exhibit(var: u32) -> Img {
    let (k, has) = ((var & 255) as usize, var >> 8);
    let set = &SETS[k % SETS.len()];
    let w = CASE * 16;
    let mut im = Img::new(w, TALL);
    let wood = [0x8a5c40, 0x8c8880, 0x54707c, 0x74683c, 0x6e4c3a][set.wing];
    // the stand, and its brass plates
    bx(&mut im, 0, 20, w, 5, 12, wood);
    match set.wing {
        0 => velvet(&mut im, w, 0x7c3c40),
        1 => velvet(&mut im, w, 0x3c5458),
        2 => tank(&mut im, w, k),
        3 => bed(&mut im, w),
        _ => board(&mut im, w),
    }
    let n = set.items.len() as i32;
    let step = (w - 6) / 5;
    let left = (w - step * n) / 2;
    for (i, id) in set.items.iter().enumerate() {
        let (x, y) = (left + i as i32 * step + (step - 16) / 2, if set.wing == 4 { 2 } else { 4 });
        let plate = (left + i as i32 * step + step / 2 - 4, 29);
        let on = has >> i & 1 == 1;
        im.rect(plate.0, plate.1, 8, 3, rgb(if on { 0xd8b458 } else { 0x9c9484 }));
        im.rect(plate.0 + 1, plate.1 + 1, 6, 1, rgb(if on { 0x8a6830 } else { 0x787064 }));
        if on {
            // its shadow, and then the thing itself
            if set.wing != 2 && set.wing != 4 {
                im.ell(x as f32 + 8.5, 20.0, 6.0, 1.4, 0x60000000)
            }
            im.blit(&crate::items::icon(*id), x, y)
        } else if set.wing == 4 {
            // a pin with nothing on it
            im.rect(x + 7, 9, 1, 3, rgb(0x9c9484));
            im.set(x + 7, 8, rgb(0xd0584c))
        }
    }
    // a light across the glass
    if set.wing != 3 {
        for x in [9, 12, w - 22] {
            for y in 0..14 {
                im.over(x + (14 - y) / 2, 4 + y, 0x30ffffff)
            }
        }
    }
    if has == (1 << n) - 1 {
        // finished: a ribbon on the front
        im.rect(w / 2 - 3, 24, 6, 3, rgb(0xb84840));
        im.rect(w / 2 - 1, 24, 2, 4, rgb(0xe8c860))
    }
    im
}

/// A glass case, lined.
fn velvet(im: &mut Img, w: i32, c: u32) {
    let r = ramp(c);
    im.rect(0, 1, w, 21, rgb(0x5a4434));
    im.rect(1, 2, w - 2, 19, r[1]);
    im.rect(1, 2, w - 2, 2, r[0]);
    im.rect(1, 16, w - 2, 5, r[2]);
    im.rect(0, 1, w, 1, rgb(0xd0a850));
    im.rect(0, 21, w, 1, rgb(0xa87c38))
}

/// A tank, with sand, weed and a few bubbles.
fn tank(im: &mut Img, w: i32, k: usize) {
    im.rect(0, 1, w, 21, rgb(0x3c4c54));
    for y in 2..21 {
        im.rect(1, y, w - 2, 1, tone(rgb(0x3c88a0), 0.5 - y as f32 * 0.07))
    }
    im.rect(1, 2, w - 2, 1, rgb(0xb8e4ec));
    for x in 1..w - 1 {
        let h = 2 + (hf(x / 5, k as i32, 3) * 2.0) as i32;
        im.rect(x, 21 - h, 1, h, rgb(if hash(x, k as i32, 4) % 4 == 0 { 0xb89c68 } else { 0xd8c08c }))
    }
    for i in 0..6 {
        let x = 4 + i * (w - 8) / 5 + (hash(i, k as i32, 5) % 5) as i32 - 2;
        for y in 0..5 + (hash(i, k as i32, 6) % 6) as i32 {
            im.set(x + (y / 2) % 2, 19 - y, rgb(if y % 3 == 0 { 0x6cac6c } else { 0x488454 }))
        }
        im.set(x + 5, 5 + (hash(i, k as i32, 7) % 9) as i32, rgb(0xd8f0f4))
    }
    im.rect(0, 1, w, 1, rgb(0x70848c));
    im.rect(0, 21, w, 1, rgb(0x2c3a40))
}

/// A trough of earth with moss on it.
fn bed(im: &mut Img, w: i32) {
    im.rect(0, 15, w, 8, rgb(0x6a5030));
    im.rect(1, 16, w - 2, 5, rgb(0x54402c));
    for x in 1..w - 1 {
        if hash(x / 2, 3, 8) % 3 > 0 {
            im.rect(x, 16 + (hash(x, 1, 8) % 4) as i32, 1, 2, rgb(if x % 3 == 0 { 0x7ca058 } else { 0x5c8448 }))
        }
    }
    im.rect(0, 15, w, 1, rgb(0xa8885c));
    im.rect(0, 22, w, 1, rgb(0x4c3a24))
}

/// A framed board in cream paper, with a line ruled for every label.
fn board(im: &mut Img, w: i32) {
    im.rect(0, 0, w, 23, rgb(0x5a3c2c));
    im.rect(0, 0, w, 1, rgb(0x94684a));
    im.rect(2, 2, w - 4, 19, rgb(0xf0e6cc));
    im.rect(2, 2, w - 4, 1, rgb(0xc8b894));
    im.rect(2, 2, 1, 19, rgb(0xd8caa8));
    for x in 0..5 {
        im.rect(7 + x * 18, 19, 10, 1, rgb(0xb0a080))
    }
}
