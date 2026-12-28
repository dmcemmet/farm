//! Every tool in every metal, and turned about: `cargo run -p art --example tools OUT.png`.
use art::canvas::*;
fn main() {
    let ids = ["hoe", "axe", "pick", "scythe", "can"];
    let mut o = Img::new(18 * 6 + 64 * 6, 64 * 5);
    o.px.fill(rgb(0x7ab858));
    for (j, id) in ids.iter().enumerate() {
        for t in 0..6 {
            o.blit(&art::items::tool(id, t), t as i32 * 18 + 1, j as i32 * 64 + 20)
        }
        for k in 0..if *id == "can" { 0 } else { 6 } {
            let a = [-1.9f32, -1.2, -0.4, 0.3, -1.4, 1.4][k];
            let (long, flat) = if k > 3 { (0.8, 0.55) } else { (1.0, 1.0) };
            o.blit(&art::tools::swung(id, k as u8, a, long, 1.0, flat), 108 + k as i32 * 64, j as i32 * 64)
        }
    }
    o.save_png(std::env::args().nth(1).unwrap().as_ref(), 4).unwrap()
}
