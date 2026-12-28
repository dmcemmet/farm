//! Every mine rock in every biome, then the floor litter: cargo run --release -p art --example rocks OUT.png
use art::canvas::*;
fn main() {
    let out = std::env::args().nth(1).expect("where to");
    let mut s = Img::new(28 * 17, 30 * 11);
    for b in 0..5 {
        s.rect(0, b * 60, s.w, 60, rgb([0x5a5058, 0x4a6470, 0x5a5a40, 0x5a3430, 0x504a70][b as usize]))
    }
    for b in 0..5 {
        for k in 0..8u32 {
            s.blit(&art::props::rock(0, b as u32, k), k as i32 * 28, b * 60 + 2);
            s.blit(&art::props::litter(b as u32, k + 1), 230 + k as i32 * 22, b * 60 + 6)
        }
        for k in 1..9 {
            for v in 0..2 {
                s.blit(&art::props::rock(k, b as u32, v * 3 + b as u32), (k as i32 - 1) * 56 + v as i32 * 28, b * 60 + 32)
            }
        }
    }
    s.blit(&art::props::rock(9, 0, 0), 430, 2);
    s.save_png(out.as_ref(), 4).unwrap();
}
