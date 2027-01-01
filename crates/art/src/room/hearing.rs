//! Inside the Listening House: bowls in the walls, bowls on stands, and a screen with somebody's seat behind it.
use super::*;

const SAND: u32 = 0xb8a684;

/// As wide as a washbasin, with the dark showing unless there is a lid on it.
fn bowl(im: &mut Img, x: i32, y: i32, lid: bool) {
    let r = ramp(0xd0c09c);
    for (j, h) in [8, 8, 7, 6, 4].into_iter().enumerate() {
        im.rect(x - h, y + 2 + j as i32, h * 2 + 1, 1, r[3 - (j > 2) as usize]);
        im.rect(x + h - 2, y + 2 + j as i32, 3, 1, r[1])
    }
    im.ell(x as f32 + 0.5, y as f32 + 1.0, 8.5, 3.4, r[4]);
    if lid {
        im.ell(x as f32 + 0.5, y as f32 - 0.5, 7.5, 3.0, r[2]);
        im.ell(x as f32, y as f32 - 1.2, 6.0, 2.0, r[3]);
        im.rect(x - 1, y - 5, 3, 3, r[3]);
        im.rect(x - 1, y - 5, 3, 1, r[4])
    } else {
        im.ell(x as f32 + 0.5, y as f32 + 1.0, 6.8, 2.3, rgb(0x2c2822));
        im.ell(x as f32 + 0.5, y as f32 + 2.0, 5.0, 1.2, rgb(0x5c5444))
    }
}

pub(super) fn draw(ask: &Ask) -> Option<Img> {
    let &Ask { kind, var, .. } = ask;
    let mut im;
    match kind {
        "niches" => {
            im = Img::new(28, 30);
            for (k, (x, y)) in [(1, 0), (10, 0), (19, 0), (1, 15), (10, 15), (19, 15)].into_iter().enumerate() {
                im.rect(x, y + 2, 8, 11, rgb(0x4c4438));
                im.rect(x + 1, y, 6, 2, rgb(0x4c4438));
                im.rect(x, y + 3, 1, 10, rgb(0x3c362e));
                im.rect(x - 1, y + 13, 10, 1, tone(rgb(SAND), 1.2));
                if (k as u32 * 5 + var) % 7 != 3 {
                    let r = ramp([0xb0a080u32, 0xa88c6c, 0xa4a494][(k + var as usize) % 3]);
                    im.rect(x + 2, y + 7, 5, 1, r[4]);
                    im.rect(x + 3, y + 6, 3, 1, r[3]);
                    im.rect(x + 1, y + 8, 7, 2, r[2]);
                    im.rect(x + 2, y + 10, 5, 2, r[1])
                }
            }
            return Some(im);
        }
        "whisperbowl" => {
            im = Img::new(20, 30);
            let r = ramp(SAND);
            im.rect(3, 25, 12, 3, r[1]);
            im.rect(3, 24, 12, 2, r[3]);
            for y in 11..24 {
                im.rect(6, y, 6, 1, r[2]);
                im.rect(6, y, 2, 1, r[4]);
                im.rect(10, y, 2, 1, r[1])
            }
            im.rect(4, 12, 10, 2, r[3]);
            bowl(&mut im, 9, 6, var == 3);
            if var == 3 {
                // a label on a bit of string
                im.rect(13, 9, 1, 4, rgb(0xa84838));
                im.rect(12, 13, 5, 4, rgb(0xf4ead0));
                im.rect(13, 14, 3, 1, rgb(0x8c7c64))
            }
        }
        "hearseat" => {
            im = Img::new(18, 26);
            bx(&mut im, 1, 3, 16, 8, 6, SAND);
            bx(&mut im, 0, 12, 18, 6, 7, SAND);
            im.rect(3, 10, 12, 6, rgb(0x6c7c88));
            im.rect(3, 10, 12, 1, rgb(0x94a4ac));
            im.rect(3, 15, 12, 1, rgb(0x4c5864));
            im.rect(8, 12, 1, 1, rgb(0x4c5864))
        }
        "stonebench" => {
            im = Img::new(18, 16);
            bx(&mut im, 2, 4, 14, 6, 5, SAND);
            bx(&mut im, 0, 2, 18, 7, 3, SAND)
        }
        // a wall one stone thick, and every one of them with a hole through it
        "hearwall" => {
            im = Img::new(8, 38);
            bx(&mut im, 0, 0, 8, 16, 21, SAND);
            for y in [19, 25, 31] {
                im.rect(3, y, 2, 3, rgb(0x3c362e))
            }
            return Some(im);
        }
        _ => return None,
    }
    Some(edged(im))
}
