//! usage: who name out.png [mark]   a passer-by from every side, mid-step; with `onesword`, as Torsten is in a fight
use art::{canvas::*, chars::*};
use sim::*;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let mut l = sim::data::parse_look(sim::event::stranger(&a[1]).expect("a stranger").2);
    if let Some(m) = a.get(3) {
        l.acc.retain(|x| x != "twoswords");
        l.acc.push(m.clone())
    }
    let mut o = Img::new(CW * 9, 60);
    o.px.fill(rgb(0xb8c8a0));
    for (i, (d, p)) in [
        (Dir::Down, Pose::Walk(0)),
        (Dir::Down, Pose::Walk(1)),
        (Dir::Right, Pose::Walk(0)),
        (Dir::Right, Pose::Walk(1)),
        (Dir::Up, Pose::Walk(0)),
        (Dir::Up, Pose::Walk(1)),
        (Dir::Down, Pose::Swing(1)),
        (Dir::Right, Pose::Swing(1)),
    ]
    .into_iter()
    .enumerate()
    {
        o.blit(&sprite(&l, d, p), i as i32 * CW, 4)
    }
    o.save_png(a[2].as_ref(), 4).unwrap();
}
