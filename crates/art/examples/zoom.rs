// usage: zoom out.png scale npc...   (top: resting face, then smiling, then the walking sprite)
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let n = a.len() as i32 - 2;
    let mut p = art::canvas::Img::new(97 * n.max(5), 97 * 2 + 45);
    for q in p.px.iter_mut() { *q = 0xffe8d0a8 }
    for (i, n) in a[2..].iter().enumerate() {
        let l = &sim::DATA.npcs[sim::data::npc_ix(n).unwrap()].look;
        for (r, m) in ["", "happy"].iter().enumerate() { p.blit(&art::chars::portrait(l, m), i as i32 * 97, r as i32 * 97) }
        for (k, d) in [sim::Dir::Down, sim::Dir::Right].into_iter().enumerate() { p.blit(&art::chars::sprite(l, d, art::chars::Pose::Walk(0)), i as i32 * 97 + 10 + k as i32 * 36, 196) }
    }
    p.save_png(a[0].as_ref(), a[1].parse().unwrap()).unwrap();
}
