//! The six fruit trees through the year, ripe in their own season: cargo run --release -p art --example fruit OUT.png
use art::canvas::*;
fn main() {
    let out = std::env::args().nth(1).expect("where to");
    let ground = [0x7ab858u32, 0x5ca848, 0xc0a048, 0xd8e4f0];
    let mut s = Img::new(6 * 64, 5 * 84);
    for row in 0..5 {
        let season = [0usize, 1, 2, 3, 9][row];
        for k in 0..6 {
            let ripe = sim::world::FRUIT_TREES[k].1;
            let (se, fruit) =
                if season == 9 { (ripe, 3) } else { (season, if ripe == season { 1 + (k as u8 / 2) % 3 } else { 0 }) };
            let (x, y) = (k as i32 * 64, row as i32 * 84);
            s.rect(x, y, 64, 84, rgb(ground[se]));
            let shape = (k + row) as u32;
            let top = art::props::tree_top(10 + k as u8, se, fruit, shape);
            let bare = se == 3;
            if !bare {
                s.blit(&art::props::tree_trunk(10 + k as u8), x + 18, y + 52)
            }
            s.blit(&top, x + 32 - top.w / 2, y + 82 - top.h - if bare { 0 } else { 20 });
        }
    }
    s.save_png(out.as_ref(), 4).unwrap();
}
