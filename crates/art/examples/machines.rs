//! Everything a farmer can set down, at rest and at work: `cargo run -p art --example machines OUT.png`.
use art::canvas::*;
fn main() {
    let all = [
        "chest",
        "furnace",
        "preserves",
        "keg",
        "cheese_press",
        "mayo_maker",
        "mill",
        "seed_maker",
        "loom",
        "bee_house",
        "sprinkler",
        "sprinkler_row",
        "sprinkler_spin",
        "sprinkler_feed",
        "sprinkler_tower",
        "scarecrow",
        "torch",
        "flower_pot",
    ];
    let mut o = Img::new(all.len() as i32 * 25, 104);
    o.px.fill(rgb(0x6a9a50));
    for (i, k) in all.iter().enumerate() {
        for on in [false, true] {
            let im = art::props::machine(k, on as u8, on);
            o.blit(&im, i as i32 * 25 + 12 - im.w / 2, 50 + on as i32 * 52 - im.h)
        }
    }
    o.save_png(std::env::args().nth(1).unwrap().as_ref(), 4).unwrap()
}
