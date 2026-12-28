use art::canvas::*;
use art::chars::*;
use sim::*;
fn main() {
    let n = DATA.npcs.len() as i32;
    let mut o = Img::new(CW * 14, (n + 1) / 2 * CH);
    for p in o.px.iter_mut() {
        *p = rgb(0x7ab858)
    }
    for (i, c) in DATA.npcs.iter().enumerate() {
        let mut x = (i as i32 % 2) * CW * 7;
        for (d, p) in [
            (Dir::Down, Pose::Walk(0)),
            (Dir::Down, Pose::Walk(1)),
            (Dir::Right, Pose::Walk(0)),
            (Dir::Right, Pose::Walk(1)),
            (Dir::Up, Pose::Walk(0)),
            (Dir::Right, Pose::Swing(1)),
            (Dir::Down, Pose::Hold),
        ] {
            o.blit(&sprite(&c.look, d, p), x, i as i32 / 2 * CH);
            x += CW
        }
    }
    o.save_png("out/chars.png".as_ref(), 3).unwrap();
    let mut p = Img::new(98 * 7, 98 * 5);
    for q in p.px.iter_mut() {
        *q = rgb(0xe8d0a8)
    }
    for (i, c) in DATA.npcs.iter().enumerate() {
        p.blit(&portrait(&c.look, "", 1), (i as i32 % 7) * 98, i as i32 / 7 * 98)
    }
    for (i, (k, m)) in [(0, "happy"), (3, "sad"), (7, "angry"), (12, "surprised"), (4, "love"), (8, "happy")].iter().enumerate() {
        p.blit(&portrait(&DATA.npcs[*k].look, m, 1), ((i as i32 + 4) % 7) * 98, 98 * (3 + (i as i32 + 4) / 7))
    }
    p.save_png("out/portraits.png".as_ref(), 2).unwrap();
}
