//! What can be gathered in each season, and the flowers that are sown, growing and in the bag: `cargo run -p art --example wild OUT.png`.
use art::canvas::*;
use sim::farm::FORAGE;
fn main() {
    let mut o = Img::new(700, 6 * 40);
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
    // and the flowers that are sown, in the field and in the bag
    for (i, c) in sim::data::DATA.crops.iter().filter(|c| c.form == "flower").enumerate() {
        let (x, y) = (i as i32 % 12 * 54 + 4, 4 * 30 + 44 + i as i32 / 12 * 42);
        o.blit(
            &art::crops::crop("flower", c.item.key(), c.stages.len(), c.stages.len(), true, false, c.a, c.b, i as u32),
            x,
            y - 36,
        );
        o.blit(&art::items::icon(c.item), x + 28, y - 18)
    }
    o.save_png(std::env::args().nth(1).unwrap().as_ref(), 3).unwrap()
}
