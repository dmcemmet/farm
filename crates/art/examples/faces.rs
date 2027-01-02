//! usage: faces out.png [mood]   every neighbour on one sheet
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let mood = a.get(1).cloned().unwrap_or_default();
    let n = sim::DATA.npcs.len() as i32;
    let mut p = art::canvas::Img::new(290 * 6, 290 * ((n + 5) / 6));
    for q in p.px.iter_mut() {
        *q = 0xffdcd4c4
    }
    for (i, n) in sim::DATA.npcs.iter().enumerate() {
        p.blit(&art::chars::portrait(&n.look, &mood, 3), i as i32 % 6 * 290, i as i32 / 6 * 290)
    }
    p.save_png(a[0].as_ref(), 1).unwrap();
}
