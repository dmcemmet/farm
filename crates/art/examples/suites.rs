//! Every piece of furniture in every set, in rows.
use art::canvas::*;
fn main() {
    let styles = ["cottage", "meadow", "harbour", "manor", "fenland"];
    let all = std::env::args().nth(2).is_some();
    let kinds: Vec<_> = sim::home::KINDS.iter().filter(|k| k.suited != all).collect();
    let mut o = Img::new(980, 5 * 150);
    o.rect(0, 0, o.w, o.h, rgb(0xb88c5c));
    for (j, s) in styles.iter().enumerate() {
        let (mut x, mut y) = (4, j as i32 * 150 + 60);
        o.rect(0, j as i32 * 150, o.w, 1, rgb(0x402820));
        for k in &kinds {
            for t in 0..if matches!(k.id, "chair" | "armchair") { k.turns } else { 1 } {
                let var = match k.prop {
                    "table" => 202 + j as u32 * 10000,
                    "rug" => (k.w * 100 + k.h) as u32,
                    _ => t as u32 + if k.lies == sim::home::Lies::Wall { j as u32 } else { 0 },
                };
                let im = art::props::prop(k.prop, var, 0, 0, false, s);
                if x + im.w > o.w {
                    x = 4;
                    y += 66
                }
                o.blit(&im, x, y - im.h);
                x += im.w + 4
            }
        }
    }
    o.save_png(std::env::args().nth(1).unwrap().as_ref(), 2).unwrap();
}
