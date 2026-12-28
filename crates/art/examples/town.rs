//! The whole harbour town with its buildings, or a sheet of the harbour sprites: cargo run --release -p art --example town OUT.png [sprites]
use art::canvas::*;
use sim::map::*;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a.len() > 2 {
        let mut s = Img::new(620, 420);
        s.px.fill(rgb(0x7ab060));
        let (mut x, mut y) = (4, 4);
        for k in ["tearoom", "school", "harbour", "netloft", "gablehouse", "lamphouse"] {
            let im = art::build::building(k, 0, 0, false).unwrap().0;
            if x + im.w > 620 {
                x = 4;
                y += 130
            }
            s.blit(&im, x, y);
            x += im.w + 8
        }
        x = 4;
        y = 272;
        for k in ["ship", "fountain", "crane", "bollard", "lobsterpots"] {
            let im = art::props::prop(k, 0, 0, 0, false, "");
            s.blit(&im, x, y + 134 - im.h);
            x += im.w + 10
        }
        return s.save_png(a[1].as_ref(), 3).unwrap();
    }
    let m = static_map(MapId::Town);
    let mut im = art::terrain::bake(m, 0);
    for p in im.px.iter_mut() {
        if *p >> 24 < 0xf0 {
            *p = rgb(0x4c8cb4)
        }
    }
    let mut v: Vec<_> = m.props.iter().collect();
    v.sort_by_key(|p| p.y + p.h);
    for p in v {
        let s = if p.kind == "bigtree" || p.kind.ends_with("tree") {
            art::props::tree_top(0, 0, 0, 0)
        } else if p.kind == "pasture_animal" {
            continue;
        } else {
            art::build::building(&p.kind, 0, 0, false)
                .map(|b| b.0)
                .unwrap_or_else(|| art::props::prop(&p.kind, p.var % 12, 0, 0, false, ""))
        };
        im.blit(&s, p.x * 16 + p.w * 8 - s.w / 2, (p.y + p.h) * 16 - s.h)
    }
    im.save_png(a[1].as_ref(), 1).unwrap();
}
