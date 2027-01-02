//! Ladder Hill, piece by piece and in every season: `cargo run --release -p art --example hill OUT.png`.
use art::canvas::*;
fn main() {
    let out = std::env::args().nth(1).unwrap();
    let mut p = Img::new(800, 1000);
    for s in 0..4usize {
        let y = s as i32 * 250;
        p.rect(0, y, 800, 250, [0xff6aa850, 0xff5a9c48, 0xff9c9448, 0xffd8e0f0][s]);
        for k in 0..5 {
            p.blit(&art::props::vines(8, k, k % 2 == 1, s), 6 + (k as i32 % 3) * 140, y + 6 + (k as i32 / 3) * 50)
        }
        p.blit(&art::props::vines(8, 3, false, s), 286, y + 56);
        let put = |p: &mut Img, k: &str, v: u32, x: i32, foot: i32| {
            let im = art::props::prop(k, v, s, 0, s == 2, "");
            p.blit(&im, x, y + foot - im.h)
        };
        put(&mut p, "terrace", 8, 6, 140);
        put(&mut p, "ladder", 0, 134, 140);
        put(&mut p, "terrace", 6, 182, 140);
        put(&mut p, "oldvine", 0, 430, 80);
        put(&mut p, "stonehut", 0, 510, 80);
        for (i, k) in ["winepress", "treadtub", "yearrack", "lastrack"].iter().enumerate() {
            put(&mut p, k, 5 * (i % 2 == 0) as u32, 580 + i as i32 * 52, 80)
        }
        for (i, im) in [
            art::build::building("presshouse", 0, s, s == 2).map(|b| b.0),
            art::ruin::ruined("presshouse", 0, s, false, true),
            art::ruin::raising("presshouse", 0, s, false, true),
        ]
        .into_iter()
        .enumerate()
        {
            p.blit(&im.unwrap(), 300 + i as i32 * 166 - 6, y + 120)
        }
    }
    p.save_png(out.as_ref(), 2).unwrap();
}
