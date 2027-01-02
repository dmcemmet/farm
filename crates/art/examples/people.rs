//! usage: people out_dir [scale]   every neighbour's portrait (six to a sheet, moods last) and walking sprites, large
use art::{canvas::*, chars::*};
use sim::*;
fn lay(im: &mut Img, q: &Img, x: i32, y: i32) {
    for v in 0..q.h {
        for u in 0..q.w {
            let c = q.get(u, v);
            let a = (c >> 24) as f32 / 255.0;
            if a > 0.0 {
                let b = im.get(x + u, y + v);
                im.set(x + u, y + v, mix(b, c | 0xff000000, a))
            }
        }
    }
}
/// `people <dir> 3 winter` has everybody in their coats.
fn seen(c: &sim::data::NpcDef) -> sim::data::Look {
    match &c.winter {
        Some(w) if std::env::args().any(|a| a == "winter") => c.look.clone().wrapped(w),
        _ => c.look.clone(),
    }
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let s: i32 = a.get(1).map_or(6, |v| v.parse().unwrap());
    let n = &DATA.npcs;
    let w = 96 * s + 8;
    for page in 0..n.len().div_ceil(6) {
        let mut p = Img::new(w * 3, w * 2);
        p.px.fill(rgb(0xb8a88c));
        for i in 0..6 {
            if let Some(c) = n.get(page * 6 + i) {
                lay(&mut p, &portrait(&seen(c), "", s), i as i32 % 3 * w, i as i32 / 3 * w)
            }
        }
        p.save_png(format!("{}/p{page}.png", a[0]).as_ref(), 1).unwrap();
    }
    let m = ["", "happy", "sad", "angry", "surprised", "love"];
    let w = 96 * 3 + 6;
    let mut p = Img::new(w * 6, w * 5);
    p.px.fill(rgb(0xb8a88c));
    for (r, k) in [0usize, 7, 9, 12, 17].iter().enumerate() {
        for (i, m) in m.iter().enumerate() {
            lay(&mut p, &portrait(&n[*k].look, m, 3), i as i32 * w, r as i32 * w)
        }
    }
    p.save_png(format!("{}/moods.png", a[0]).as_ref(), 1).unwrap();
    for part in 0..n.len().div_ceil(9) {
        let mut o = Img::new(CW * 9, 9 * (CH + 2));
        o.px.fill(rgb(0x7ab858));
        for r in 0..9 {
            if let Some(c) = n.get(part * 9 + r) {
                for (i, (d, p)) in [
                    (Dir::Down, Pose::Walk(0)),
                    (Dir::Down, Pose::Walk(1)),
                    (Dir::Down, Pose::Walk(3)),
                    (Dir::Right, Pose::Walk(0)),
                    (Dir::Right, Pose::Walk(1)),
                    (Dir::Right, Pose::Walk(3)),
                    (Dir::Up, Pose::Walk(0)),
                    (Dir::Left, Pose::Swing(1)),
                    (Dir::Down, Pose::Hold),
                ]
                .iter()
                .enumerate()
                {
                    o.blit(&sprite(&seen(c), *d, *p), i as i32 * CW, r as i32 * (CH + 2))
                }
            }
        }
        o.save_png(format!("{}/s{part}.png", a[0]).as_ref(), 5).unwrap();
    }
    // the player: every hair cut, outfit and extra, across skins and hair colours
    use sim::world::*;
    let s = 3;
    let (w, h) = (96 * s + 6, 96 * s + CH * 3 + 4);
    let mut p = Img::new(w * 6, h * 2);
    p.px.fill(rgb(0xb8a88c));
    for i in 0..12usize {
        let mut n = i as i32 * 100;
        let av = Avatar::chance(|m| {
            n += 1;
            art::canvas::hash(7, n, 5) as usize % m
        });
        let (l, x, y) = (av.look(), i as i32 % 6 * w, i as i32 / 6 * h);
        lay(&mut p, &portrait(&l, "", s), x, y);
        for (k, d) in [Dir::Down, Dir::Right, Dir::Up].iter().enumerate() {
            let q = sprite(&l, *d, Pose::Walk(0));
            for v in 0..q.h * 3 {
                for u in 0..q.w * 3 {
                    let c = q.get(u / 3, v / 3);
                    if c >> 24 != 0 {
                        p.set(x + k as i32 * 96 + u, y + 96 * s + v, c)
                    }
                }
            }
        }
    }
    p.save_png(format!("{}/you.png", a[0]).as_ref(), 1).unwrap();
    // and one row for everything that can be chosen, all else being equal
    for page in 0..3 {
        let cs: Vec<_> = CHOICES.iter().filter(|c| c.page == page && matches!(c.range, Range::Names(_))).collect();
        let mut p = Img::new(11 * 98, cs.iter().map(|c| 1 + (c.range.len() as i32 - 1) / 11).sum::<i32>() * 148);
        p.px.fill(rgb(0xb8a88c));
        let mut y = 0;
        for c in cs {
            for i in 0..c.range.len() {
                let mut a = Avatar::fresh();
                a.age = 1;
                if matches!(c.name, "Beard" | "Face shape")
                    || c.name == "Hair" && i > 21
                    || page == 0 && i % 2 == 1 && c.name != "Gender"
                {
                    (a.gender, a.hair, a.top) = (MAN, 0, 5)
                }
                if matches!(c.name, "Legs" | "Footwear" | "Extra") {
                    a.top = 5
                }
                if c.name == "Face shape" {
                    a.hair = 22
                }
                *(c.at)(&mut a) = i;
                let l = a.look();
                let (x, y) = (i as i32 % 11 * 98, y + i as i32 / 11 * 148);
                lay(&mut p, &portrait(&l, "", 1), x, y);
                for (k, d) in [Dir::Down, Dir::Right, Dir::Up].iter().enumerate() {
                    p.blit(&sprite(&l, *d, Pose::Walk(if k == 1 { 1 } else { 0 })), x + k as i32 * 32, y + 97)
                }
            }
            y += (1 + (c.range.len() as i32 - 1) / 11) * 148
        }
        p.save_png(format!("{}/choices{page}.png", a[0]).as_ref(), 2).unwrap();
    }
    // every frame of six builds
    let mut o = Img::new(CW * 15, 6 * (CH + 2));
    o.px.fill(rgb(0x7ab858));
    for (r, k) in [0usize, 15, 13, 24, 12, 22].iter().enumerate() {
        let mut i = 0;
        for (d, ps) in [
            (
                Dir::Down,
                vec![Pose::Walk(1), Pose::Walk(2), Pose::Walk(3), Pose::Swing(0), Pose::Swing(1), Pose::Swing(2), Pose::Sit],
            ),
            (
                Dir::Right,
                vec![Pose::Walk(1), Pose::Walk(2), Pose::Walk(3), Pose::Swing(0), Pose::Swing(1), Pose::Swing(2), Pose::Hold],
            ),
            (Dir::Up, vec![Pose::Walk(1)]),
        ] {
            for p in ps {
                o.blit(&sprite(&n[*k].look, d, p), i * CW, r as i32 * (CH + 2));
                i += 1
            }
        }
    }
    o.save_png(format!("{}/frames.png", a[0]).as_ref(), 4).unwrap();
}
