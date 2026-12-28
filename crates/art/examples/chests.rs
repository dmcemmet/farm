//! The chests side by side, for a close look: `cargo run -p art --example chests OUT.png`.
use art::canvas::*;
fn main() {
    let v = [
        art::props::machine("chest", 0, false),
        art::props::ground_obj("treasure", 0, false, 0),
        art::props::prop("shipbin", 0, 0, 0, false, ""),
        art::room::piece("chestbox", 0, 0, 0, false, "").unwrap(),
        art::room::piece("toybox", 0, 0, 0, false, "").unwrap(),
        art::loot::cache(1, 0, false),
        art::items::icon(sim::data::it("chest")),
    ];
    let mut o = Img::new(v.iter().map(|i| i.w + 6).sum(), 40);
    o.px.fill(rgb(0x6a9a50));
    let mut x = 3;
    for i in &v {
        o.blit(i, x, 38 - i.h);
        x += i.w + 6
    }
    o.save_png(std::env::args().nth(1).unwrap().as_ref(), 8).unwrap()
}
