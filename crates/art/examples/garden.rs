//! What stands in a garden, in every season: `cargo run -p art --example garden OUT.png`.
use art::canvas::*;
fn main() {
    let all = [
        "white_fence",
        "box_hedge",
        "topiary_tree",
        "flower_trough",
        "rose_arch",
        "bird_bath",
        "garden_sundial",
        "garden_gnome",
        "pinwheel",
        "garden_lantern",
        "garden_fountain",
        "brick_path",
        "stepping_path",
    ];
    let mut o = Img::new(all.len() as i32 * 40, 4 * 54);
    for s in 0..4 {
        o.rect(0, s * 54, o.w, 54, rgb([0x6aa850, 0x5a9c48, 0x9c9448, 0xd8e0f0][s as usize]));
        for (i, k) in all.iter().enumerate() {
            let im = art::props::machine(k, (s + 4 * s) as u8, s % 2 == 1);
            o.blit(&im, i as i32 * 40 + 20 - im.w / 2, s * 54 + 51 - im.h)
        }
    }
    o.save_png(std::env::args().nth(1).unwrap().as_ref(), 3).unwrap()
}
