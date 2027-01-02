//! usage: beast out.png [strzyga]   every monster, or every mood of her, one to a row
use art::{beasts, canvas::*, strzyga};
fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a.len() > 2 {
        let (n, z) = (strzyga::FRAMES as i32, strzyga::SIZE);
        let mut o = Img::new(z * n / 2, z * strzyga::MOODS.len() as i32);
        o.px.fill(rgb(0x6a5850));
        for (r, m) in strzyga::MOODS.iter().enumerate() {
            for k in 0..n / 2 {
                o.blit(&strzyga::strzyga(m, k as u32 * 2 + 1), k * z, r as i32 * z)
            }
        }
        return o.save_png(a[1].as_ref(), 2).unwrap();
    }
    let all: Vec<_> = sim::mine::MONSTERS.iter().filter(|m| m.id != "unsaid").collect();
    let mut o = Img::new(50 * 10, 50 * all.len() as i32 + 60);
    o.px.fill(rgb(0x6a5850));
    for (r, m) in all.iter().enumerate() {
        let shots = [
            ("move", 0),
            ("move", 2),
            ("move", 5),
            ("wind", 4),
            ("wind", 7),
            ("strike", 1),
            ("strike", 5),
            ("rest", 1),
            ("rest", 5),
            ("hurt", 2),
        ];
        for (k, (mood, f)) in shots.iter().enumerate() {
            let im = beasts::beast(m.id, mood, *f);
            if im.w > 50 {
                if k % 2 == 1 {
                    o.blit(&im, (k as i32 / 2) * 100, r as i32 * 50)
                }
            } else {
                o.blit(&im, k as i32 * 50, r as i32 * 50)
            }
        }
    }
    o.save_png(a[1].as_ref(), 3).unwrap();
}
