//! Birthday cards, and the marks on the calendar.
use crate::canvas::*;

/// The size of a card.
pub const W: i32 = 72;
pub const H: i32 = 50;

/// The picture on the front of one of the post office's cards.
pub fn front(k: usize) -> Img {
    let mut im = Img::new(W, H);
    im.rect(0, 0, W, H, rgb(0xfaf2de));
    let (x0, y0, w, h) = (4, 4, W - 8, H - 8);
    let sky = [0xe4ecd0u32, 0x34485c, 0xf4d8c0, 0xb8d8e0, 0xc8e0d8][k % 5];
    im.rect(x0, y0, w, h, rgb(sky));
    match k % 5 {
        0 => {
            for (i, (x, y)) in [(14, 20), (24, 13), (35, 18), (46, 12), (57, 20)].into_iter().enumerate() {
                let c = [0xd86858u32, 0xe8b848, 0x7c9cc8, 0xf0a8a0, 0xe8d8f0][i];
                im.line(x, y, 36 + (x - 36) / 4, 44, rgb(0x5c8c50));
                im.ell(x as f32 + 3.0, y as f32 + 10.0, 3.0, 1.4, rgb(0x78a868));
                for (dx, dy) in [(-3, 0), (3, 0), (0, -3), (0, 3)] {
                    im.ell((x + dx) as f32, (y + dy) as f32, 2.6, 2.6, rgb(c))
                }
                im.ell(x as f32, y as f32, 1.8, 1.8, rgb(0xf8e8a0))
            }
            im.rect(31, 38, 11, 3, rgb(0xb4503c))
        }
        1 => {
            for (x, y) in [(10, 9), (19, 15), (28, 8), (50, 10), (60, 16), (14, 24), (62, 7)] {
                im.set(x, y, rgb(0xf8f0c8))
            }
            for (r, c) in [(15.0, 0x4c5c60u32), (11.0, 0x78745c), (7.0, 0xb8a060)] {
                im.ell(38.0, 17.0, r, r * 0.8, rgb(c))
            }
            im.rect(34, 13, 9, 9, rgb(0xffe8a0));
            im.rect(33, 11, 11, 2, rgb(0x5a4a3c));
            im.poly(&[(33.0, 11.0), (38.5, 6.0), (44.0, 11.0)], rgb(0x7a5a40));
            im.poly(&[(34.0, 22.0), (43.0, 22.0), (46.0, 46.0), (31.0, 46.0)], rgb(0xc8bca4));
            im.poly(&[(40.0, 22.0), (43.0, 22.0), (46.0, 46.0), (41.0, 46.0)], rgb(0x9c9080));
            im.rect(x0, 41, w, 5, rgb(0x4c6450))
        }
        2 => {
            im.ell(36.0, 40.0, 22.0, 4.0, rgb(0xd8b090));
            im.rect(20, 25, 33, 14, rgb(0xf0c8b8));
            im.rect(20, 25, 33, 5, rgb(0xfff8ee));
            for i in 0..8 {
                im.rect(21 + i * 4, 29, 2, 2 + (i * 5 % 3), rgb(0xfff8ee))
            }
            im.rect(20, 35, 33, 2, rgb(0xc86858));
            for (i, x) in [26, 36, 46].into_iter().enumerate() {
                im.rect(x, 17, 2, 8, rgb([0x78a8b8u32, 0xd8a848, 0x88b070][i]));
                im.rect(x, 13, 2, 3, rgb(0xf8b040));
                im.set(x, 12, rgb(0xfff0a0))
            }
        }
        3 => {
            im.rect(x0, 34, w, 12, rgb(0x5c98a8));
            for x in (6..64).step_by(9) {
                im.rect(x, 38 + x % 4, 5, 1, rgb(0x98c4cc))
            }
            im.rect(32, 30, 6, 16, rgb(0x8c6c50));
            im.blob(&[(22.0, 22.0), (30.0, 17.0), (42.0, 18.0), (50.0, 24.0), (40.0, 30.0), (28.0, 29.0)], rgb(0xfcfaf4));
            im.poly(&[(30.0, 21.0), (46.0, 20.0), (56.0, 26.0), (40.0, 27.0)], rgb(0x9ca8b0));
            im.ell(25.0, 17.0, 5.5, 5.0, rgb(0xfcfaf4));
            im.set(23, 16, rgb(0x2c2828));
            im.poly(&[(20.0, 17.0), (13.0, 19.0), (20.0, 20.0)], rgb(0xe8a838));
            // off with somebody's envelope
            im.rect(9, 18, 8, 6, rgb(0xfff8e8));
            im.line(9, 18, 13, 21, rgb(0xb8a488));
            im.line(16, 18, 13, 21, rgb(0xb8a488))
        }
        _ => {
            im.ell(58.0, 12.0, 4.5, 4.5, rgb(0xf8d878));
            im.ell(20.0, 40.0, 26.0, 14.0, rgb(0x8cb870));
            im.ell(56.0, 42.0, 24.0, 12.0, rgb(0x74a45c));
            im.rect(x0, 38, w, 8, rgb(0x68984c));
            im.rect(24, 22, 20, 14, rgb(0xe8dcc0));
            im.poly(&[(21.0, 23.0), (34.0, 12.0), (47.0, 23.0)], rgb(0xa05444));
            im.rect(31, 27, 6, 9, rgb(0x7a4a34));
            for x in [26, 39] {
                im.rect(x, 26, 3, 4, rgb(0xf8dc90))
            }
            for i in 0..12 {
                im.rect(8 + i * 5, 40 + i % 2 * 3, 3, 2, rgb([0xe08840u32, 0xd85848, 0xe8c850][i as usize % 3]))
            }
        }
    }
    // nothing spills over the white edge
    for (x, y, w, h) in [(0, 0, W, 4), (0, H - 4, W, 4), (0, 0, 4, H), (W - 4, 0, 4, H)] {
        im.rect(x, y, w, h, rgb(0xfaf2de))
    }
    im.rect(0, H - 1, W, 1, rgb(0xd0c0a0));
    im.rect(W - 1, 0, 1, H, rgb(0xd0c0a0));
    im
}

/// A paper lantern, for a festival.
pub fn lantern() -> Img {
    let mut im = Img::new(16, 20);
    let c = ramp(0xd87840);
    im.rect(7, 0, 2, 3, rgb(0xb8a080));
    im.ell(8.0, 9.0, 6.0, 6.4, c[2]);
    im.ell(8.0, 8.4, 4.0, 5.2, c[3]);
    im.ell(8.0, 9.0, 2.2, 3.6, rgb(0xffe8a0));
    im.rect(5, 2, 6, 2, rgb(0x6a4a34));
    im.rect(5, 14, 6, 2, rgb(0x6a4a34));
    im.rect(7, 16, 2, 3, rgb(0xc04838));
    im.outline();
    im
}
