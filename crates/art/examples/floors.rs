//! Floors of the mine, side by side, half size: `cargo run -p art --example floors out.png [floor] [seed]`
use art::canvas::Img;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let first: u32 = a.get(2).and_then(|s| s.parse().ok()).unwrap_or(0);
    let seed: u64 = a.get(3).and_then(|s| s.parse().ok()).unwrap_or(1);
    let mut o = Img::new(4 * 460, 5 * 350);
    for i in 0..20u32 {
        let f = if first > 0 {
            first
        } else {
            [6, 7, 8, 9, 26, 27, 28, 29, 46, 47, 48, 49, 66, 67, 68, 69, 86, 87, 88, 89][i as usize]
        };
        let (m, _) = sim::mine::digger::dug(seed + if first > 0 { i as u64 } else { 0 }, f);
        let im = art::terrain::bake(&m, 0);
        for y in 0..(im.h / 2).min(346) {
            for x in 0..(im.w / 2).min(456) {
                let c = im.get(x * 2, y * 2);
                let c = if c >> 24 == 255 { c } else { [0xff3878a0, 0xffe07030][(m.biome == 3) as usize] };
                o.set((i % 4) as i32 * 460 + x, (i / 4) as i32 * 350 + y, c)
            }
        }
        for p in m.props.iter().filter(|p| p.kind == "mineexit") {
            o.rect((i % 4) as i32 * 460 + p.x * 8, (i / 4) as i32 * 350 + p.y * 8, 8, 8, 0xffffff00)
        }
    }
    o.save_png(a[1].as_ref(), 1).unwrap()
}
