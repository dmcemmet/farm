//! Reedmere's nine houses in summer, in winter and after dark: `cargo run --release -p art --example reed OUT.png`.
use art::canvas::*;
fn main() {
    let mut p = Img::new(102 * 9, 124 * 3);
    for (row, (season, lit, ground)) in
        [(1, false, 0xff5a9c48u32), (3, false, 0xffd8e0f0), (2, true, 0xff9c9448)].into_iter().enumerate()
    {
        p.rect(0, row as i32 * 124, p.w, 124, ground);
        for k in 0..9 {
            let im = art::build::building("reedhouse", k, season, lit).unwrap().0;
            p.blit(&im, k as i32 * 102 + (102 - im.w) / 2, row as i32 * 124 + 121 - im.h)
        }
    }
    p.save_png(std::env::args().nth(1).unwrap().as_ref(), 2).unwrap();
}
