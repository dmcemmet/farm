//! Things as they lie on the ground after coming loose: `cargo run --release -p art --example small OUT.png`.
use art::canvas::*;
fn main() {
    let n = sim::data::DATA.items.len() as i32;
    let mut o = Img::new(30 * 16, (n / 30 + 1) * 16);
    o.px.fill(rgb(0x7ab858));
    for i in 0..n {
        let im = art::items::small(sim::data::ItemId(i as u16));
        o.blit(&im, i % 30 * 16 + 8 - im.w / 2, i / 30 * 16 + 14 - im.h)
    }
    o.save_png(std::env::args().nth(1).unwrap().as_ref(), 4).unwrap()
}
