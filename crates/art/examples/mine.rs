//! Everything that stands about in the mine, region by region: `cargo run -p art --example mine OUT.png`.
use art::canvas::*;
fn main() {
    let mut o = Img::new(560, 5 * 46);
    o.px.fill(rgb(0x6a5648));
    for b in 0..5u32 {
        let mut x = 4;
        let mut v: Vec<Img> = vec![];
        for k in 0..3 {
            for open in [false, true] {
                v.push(art::loot::cache(k, b, open))
            }
        }
        for k in ["crate", "ladder", "lever", "treasure", "fountain", "lift"] {
            v.push(art::props::ground_obj(k, b, false, 0));
            if matches!(k, "lever" | "fountain") {
                v.push(art::props::ground_obj(k, b, true, 0))
            }
        }
        for i in v {
            o.blit(&i, x, b as i32 * 46 + 44 - i.h);
            x += i.w + 5
        }
    }
    o.save_png(std::env::args().nth(1).unwrap().as_ref(), 4).unwrap()
}
