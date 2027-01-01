// usage: beast out.png   every mood of the strzyga, one to a row
use art::{canvas::*, strzyga::*};
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (n, z) = (FRAMES as i32, SIZE);
    let mut o = Img::new(z * n / 2, z * MOODS.len() as i32);
    o.px.fill(rgb(0x6a5850));
    for (r, m) in MOODS.iter().enumerate() {
        for k in 0..n / 2 {
            o.blit(&strzyga(m, k as u32 * 2 + 1), k * z, r as i32 * z)
        }
    }
    o.save_png(a[1].as_ref(), 2).unwrap();
}
