//! Every building that can be found broken: whole, broken and with the builders in.
use art::canvas::*;
fn main() {
    let kinds = [
        ("coop", 1, true),
        ("barn", 1, true),
        ("farmhouse", 0, false),
        ("tearoom", 0, true),
        ("school", 0, true),
        ("netloft", 0, true),
        ("gablehouse", 0, true),
        ("museum", 0, false),
        ("harbour", 0, false),
    ];
    let mut im = Img::new(3 * 190, kinds.len() as i32 * 140);
    im.px.fill(rgb(0x6a9a50));
    for (j, (k, v, empty)) in kinds.into_iter().enumerate() {
        let a = [
            art::build::building(k, v, 0, false).unwrap().0,
            art::ruin::ruined(k, v, 0, false, empty).unwrap(),
            art::ruin::raising(k, v, 0, false, true).unwrap(),
        ];
        for (i, p) in a.iter().enumerate() {
            im.blit(p, i as i32 * 190 + (190 - p.w) / 2, j as i32 * 140 + 136 - p.h)
        }
    }
    im.save_png(std::path::Path::new(&std::env::args().nth(1).expect("OUT.png")), 2).unwrap();
}
