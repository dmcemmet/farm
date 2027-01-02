//! Where the character creator starts: `cargo run --release -p art --example presets OUT.png`.
use art::{canvas::*, chars::*};
use sim::world::*;
fn main() {
    let mut p = Img::new(260, 160);
    p.px.fill(rgb(0xb8a88c));
    for g in [WOMAN, MAN] {
        let (l, x) = (Avatar::preset(g).look(), g as i32 * 130 + 4);
        p.blit(&portrait(&l, "", 1), x, 2);
        for (k, d) in [Dir::Down, Dir::Right, Dir::Up].iter().enumerate() {
            p.blit(&sprite(&l, *d, Pose::Walk(0)), x + k as i32 * 36, 104)
        }
    }
    p.save_png(std::env::args().nth(1).unwrap().as_ref(), 4).unwrap();
}
