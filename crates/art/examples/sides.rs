//! usage: sides out.png   everybody in profile, standing and mid-step
use art::{canvas::*, chars::*};
use sim::*;
fn main() {
    let out = std::env::args().nth(1).unwrap();
    let n = &DATA.npcs;
    let mut o = Img::new(CW * 14, (CH + 2) * n.len().div_ceil(7) as i32);
    o.px.fill(rgb(0xb8c8a0));
    for (i, c) in n.iter().enumerate() {
        for (k, p) in [Pose::Walk(0), Pose::Walk(1)].iter().enumerate() {
            o.blit(&sprite(&c.look, Dir::Right, *p), (i as i32 % 7 * 2 + k as i32) * CW, i as i32 / 7 * (CH + 2))
        }
    }
    o.save_png(out.as_ref(), 3).unwrap();
}
