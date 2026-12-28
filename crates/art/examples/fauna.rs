//! Every wild thing in every pose: `cargo run -p art --example fauna OUT.png`.
use art::canvas::*;
fn main() {
    let mut o = Img::new(26 * 8, 20 * 7);
    o.px.fill(rgb(0x7ab858));
    let mut at = 0;
    for (k, n) in [("rabbit", 3), ("squirrel", 2), ("hedgehog", 1), ("frog", 2), ("crab", 1), ("duck", 2)] {
        for c in 0..n {
            for f in 0..4 {
                o.blit(&art::wild::beast(k, c, f.min(3) % 3), at % 8 * 26 + 1, at / 8 * 20 + 1);
                at += 1
            }
        }
    }
    let mut p = Img::new(26 * 12, 20 * 3);
    p.px.fill(rgb(0x7ab858));
    for (i, k) in ["goose", "gull", "crow", "swallow", "owl", "bat", "finch", "robin", "tit"].iter().enumerate() {
        for f in 0..4 {
            p.blit(&art::wild::flier(k, f), (i as i32 % 3 * 4 + f as i32) * 26 + 1, i as i32 / 3 * 20 + 1)
        }
    }
    let a = std::env::args().nth(1).unwrap();
    o.save_png(format!("{a}/beasts.png").as_ref(), 5).unwrap();
    p.save_png(format!("{a}/fliers.png").as_ref(), 5).unwrap()
}
