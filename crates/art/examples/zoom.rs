// usage: zoom out.png scale npc...
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let mut p = art::canvas::Img::new(97 * 5, 97 * ((a.len() as i32 - 2 + 4) / 5));
    for q in p.px.iter_mut() { *q = 0xffe8d0a8 }
    for (i, n) in a[2..].iter().enumerate() { p.blit(&art::chars::portrait(&sim::DATA.npcs[sim::data::npc_ix(n).unwrap()].look, ""), i as i32 % 5 * 97, i as i32 / 5 * 97) }
    p.save_png(a[0].as_ref(), a[1].parse().unwrap()).unwrap();
}
