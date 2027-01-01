//! The farmer, frame by frame, with something in hand.
use crate::*;
use sim::world::Stack;

/// Standing, walking and eating, each way.
pub fn hands() -> Img {
    let (w, h) = (64, 72);
    let mut o = Img::new(w * 9, h * 4);
    for (j, dir) in [Dir::Down, Dir::Right, Dir::Left, Dir::Up].into_iter().enumerate() {
        for i in 0..9usize {
            let mut r = Rig::world(1, 9, 11.0).at(MapId::Farm, 36, 32, dir).with(|w| {
                w.objs.remove(&MapId::Farm);
                w.p.inv[0] = Some(Stack::new(it("bread"), 3));
                w.p.sel = 0;
            });
            r.settle();
            match i {
                0 => {}
                1..=4 => {
                    r.i.press(match dir {
                        Dir::Down => Act::Down,
                        Dir::Up => Act::Up,
                        Dir::Left => Act::Left,
                        Dir::Right => Act::Right,
                    });
                    r.run(i * 6 + 1)
                }
                _ => {
                    r.g.w.eat();
                    r.run([2, 12, 22, 34][i - 5])
                }
            }
            let im = r.picture();
            for (x, y) in (0..w).flat_map(|x| (0..h).map(move |y| (x, y))) {
                let c = im.get(im.w / 2 + (x - w / 2) * 3, im.h / 2 + (y - h / 2 - 8) * 3);
                o.set(i as i32 * w + x, j as i32 * h + y, c)
            }
        }
    }
    o
}
