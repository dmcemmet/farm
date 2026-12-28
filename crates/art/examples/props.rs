//! One sheet of outdoor and indoor props: cargo run --release -p art --example props OUT.png
use art::canvas::*;
fn main() {
    let out = std::env::args().nth(1).expect("where to");
    let mut s = Img::new(480, 400);
    s.px.fill(rgb(0x7ab858));
    let (mut x, mut y, mut mh) = (3, 3, 0);
    for k in [
        "vesper_shrine",
        "cart",
        "telescope",
        "lantern_tower",
        "well",
        "barrels",
        "birdbath",
        "planter",
        "log",
        "haybale",
        "campfire",
        "lamppost",
        "stall",
        "shipbin",
        "woodpile",
        "board",
        "sign",
        "memorial",
        "cauldron",
        "trough",
        "anvil",
        "lamp",
        "plant",
        "boat",
        "rowboat",
        "minecart",
        "umbrella",
        "crates",
        "swing",
        "slide",
        "bench",
        "picket",
        "vegbed",
        "laundry",
        "table",
        "chair",
    ] {
        let im = art::props::prop(k, if k == "table" { 201 } else { 1 }, 0, 0, false, "inn");
        if x + im.w > 477 {
            x = 3;
            y += mh + 4;
            mh = 0
        }
        s.blit(&im, x, y);
        x += im.w + 5;
        mh = mh.max(im.h);
    }
    s.save_png(out.as_ref(), 4).unwrap();
}
