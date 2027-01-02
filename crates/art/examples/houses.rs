//! Every building side by side: `cargo run --release -p art --example houses OUT.png SEASON`.
use art::canvas::*;
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let s: usize = a.get(1).and_then(|s| s.parse().ok()).unwrap_or(0);
    let mut p = Img::new(920, 1140);
    p.px.fill([0xff6aa850, 0xff5a9c48, 0xff9c9448, 0xffd8e0f0][s]);
    let (mut x, mut y, mut row) = (8, 8, 0);
    for k in "inn store museum clinic smithy carpenter ranch beachhut tearoom school harbour bakery postoffice lamphouse manor \
              farmhouse netloft gablehouse witchhut hermitage coop barn lodge florist stilthouse listening crypt tent hulk"
        .split_whitespace()
    {
        // the odd ones out are drawn as props
        let im = art::build::building(k, 1, s, false).map_or_else(|| art::props::prop(k, 1, s, 0, false, ""), |b| b.0);
        if x + im.w > p.w {
            x = 8;
            y += row + 6;
            row = 0
        }
        p.blit(&im, x, y);
        x += im.w + 8;
        row = row.max(im.h);
    }
    // the farmhouse in every colour Bram has
    for k in 1..6u8 {
        let im = art::build::building("farmhouse", sim::home::house_look(2, [k, k.min(4), k.min(4)]), s, false).unwrap().0;
        if x + im.w > p.w {
            x = 8;
            y += row + 6;
            row = 0
        }
        p.blit(&im, x, y);
        x += im.w + 8;
        row = row.max(im.h)
    }
    for done in [false, true] {
        p.blit(&art::build::hatch(done, s), x, y);
        x += 34
    }
    let m = art::props::prop("mailbox", 0, s, 0, false, "");
    p.blit(&m, x + 10, y + 60);
    p.blit(&art::props::prop("mailbox", 0, s, 1, false, ""), x + 50, y + 60);
    p.save_png(a[0].as_ref(), 2).unwrap();
}
