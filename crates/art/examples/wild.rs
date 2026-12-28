//! What can be gathered in each season, growing and in the bag: `cargo run -p art --example wild OUT.png`.
use art::canvas::*;
use sim::farm::FORAGE;
fn main() {
    let mut o = Img::new(560, 4 * 30);
    o.px.fill(rgb(0x6a9a50));
    for (s, v) in FORAGE.iter().enumerate() {
        for (i, k) in v.iter().enumerate() {
            let it = sim::data::it(k);
            let (x, y) = (i as i32 * 54 + 4, s as i32 * 30 + 28);
            if let Some(p) = art::props::gathered(it.def(), 0) {
                o.blit(&p, x, y - p.h)
            }
            o.blit(&art::items::icon(it), x + 28, y - 18)
        }
    }
    o.save_png(std::env::args().nth(1).unwrap().as_ref(), 3).unwrap()
}
