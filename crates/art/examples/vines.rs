//! usage: vines out.png   a row of vines at every stage (down) in every season (across)
use art::canvas::*;
fn main() {
    let mut o = Img::new(4 * 104, 5 * 46);
    o.px.fill(rgb(0x7cbc50));
    for s in 0..4 {
        for g in 0..5 {
            o.blit(&art::props::vines(6, g, true, s), s as i32 * 104 + 4, g as i32 * 46 + 2)
        }
    }
    o.save_png(std::env::args().nth(1).unwrap().as_ref(), 4).unwrap()
}
