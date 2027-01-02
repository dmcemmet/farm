//! The buildings you place yourself, in every season: `cargo run --release -p art --example plots OUT.png`.
use art::canvas::*;
fn main() {
    let out = std::env::args().nth(1).unwrap();
    let mut p = Img::new(620, 800);
    for s in 0..5usize {
        let (season, lit, y) = (s % 4, s == 4, s as i32 * 158);
        p.rect(0, y, 620, 158, [0xff6aa850, 0xff5a9c48, 0xff9c9448, 0xffd8e0f0][season]);
        let mut x = 8;
        for k in ["greenhouse", "storehouse", "workshed"] {
            let im = art::build::building(k, 0, season, lit).unwrap().0;
            p.blit(&im, x, y + 140 - im.h);
            x += im.w + 12
        }
        p.blit(&art::build::pond(season, false, 0), x, y + 60);
        p.blit(&art::build::pond(season, true, 0), x + 90, y + 60);
    }
    p.save_png(out.as_ref(), 2).unwrap();
}
