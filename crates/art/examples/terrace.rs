//! The terrace on the square, wall to wall beside the inn, through the year and before its last house is mended:
//! `cargo run --release -p art --example terrace OUT.png`.
use art::canvas::*;
fn main() {
    let mut p = Img::new(2 * 440, 3 * 170);
    for n in 0..6 {
        let (s, lit) = ([0, 2, 3, 1, 0, 0][n as usize], n == 3);
        let (ox, base) = (n % 2 * 440, n / 2 * 170 + 160);
        p.rect(ox, base - 160, 440, 170, [0xff6aa850, 0xff5a9c48, 0xff9c9448, 0xffd8e0f0][s]);
        p.rect(ox, base, 440, 10, rgb(0xa8a098));
        let mut x = ox + 4;
        for (k, w) in [("store", 4), ("clinic", 3), ("postoffice", 3), ("tearoom", 4), ("", 1), ("inn", 11)] {
            if !k.is_empty() {
                let im = match n {
                    4 if k == "tearoom" => art::ruin::ruined(k, 0, s, false, true).unwrap(),
                    5 if k == "tearoom" => art::ruin::raising(k, 0, s, false, true).unwrap(),
                    _ => art::build::building(k, 0, s, lit).unwrap().0,
                };
                p.blit(&im, x, base - im.h - if k == "inn" { 16 } else { 0 })
            }
            x += w * 16
        }
    }
    p.save_png(std::env::args().nth(1).expect("OUT.png").as_ref(), 2).unwrap();
}
