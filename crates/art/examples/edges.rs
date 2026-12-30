//! Which sprites have a pale edge where the dark line ought to be: `cargo run --release -p art --example edges OUT.png`.
use art::canvas::*;
use art::props::*;

/// How much of the edge, in percent, is too light to be a line. The rim of the picture counts as an edge.
fn pale(im: &Img) -> i32 {
    let lum = |c: u32| ((c >> 16 & 255) * 3 + (c >> 8 & 255) * 6 + (c & 255)) / 10;
    let (mut n, mut bad) = (0, 0);
    for y in 0..im.h {
        for x in 0..im.w {
            if im.on(x, y) && [(0, 1), (1, 0), (-1, 0), (0, -1)].iter().any(|d| !im.on(x + d.0, y + d.1)) {
                n += 1;
                bad += (lum(im.get(x, y)) > 105) as i32
            }
        }
    }
    bad * 100 / n.max(1)
}
fn main() {
    let mut v: Vec<(String, Img)> = vec![];
    for d in sim::data::DATA.items.iter() {
        let id = sim::data::it(d.id.as_str());
        v.push((format!("icon {}", d.id), art::items::icon(id)));
        v.push((format!("small {}", d.id), art::items::small(id)));
        if matches!(d.cat, sim::data::Cat::Machine | sim::data::Cat::Decor) {
            for (f, on) in [(0, false), (1, true)] {
                v.push((format!("machine {} {on}", d.id), machine(d.id.as_str(), f, on)))
            }
        }
        if grows(&d.shape) {
            v.extend(gathered(d, 0).map(|i| (format!("forage {}", d.id), i)))
        }
    }
    let mut seen = std::collections::BTreeSet::new();
    for m in sim::map::STATIC_MAPS.iter().map(|m| sim::map::static_map(*m)) {
        for p in &m.props {
            if seen.insert(p.kind.clone()) && art::build::height(&p.kind).is_none() && !p.kind.ends_with("tree") {
                v.push((format!("prop {}", p.kind), prop(&p.kind, 1, 0, 0, false, &m.style)))
            }
        }
    }
    let mut v: Vec<(i32, String, Img)> = v.into_iter().map(|(n, i)| (pale(&i), n, i)).filter(|v| v.0 > 7).collect();
    v.sort_by_key(|v| -v.0);
    let mut o = Img::new(960, 900);
    o.px.fill(rgb(0x7ab858));
    let (mut x, mut y, mut row) = (4, 4, 0);
    for (p, n, i) in &v {
        println!("{p:3} {n} {}x{}", i.w, i.h);
        if x + i.w > o.w - 4 {
            (x, y, row) = (4, y + row + 6, 0)
        }
        o.blit(i, x, y);
        x += i.w + 6;
        row = row.max(i.h)
    }
    o.save_png(std::env::args().nth(1).unwrap().as_ref(), 2).unwrap()
}
