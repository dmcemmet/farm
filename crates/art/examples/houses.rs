// usage: houses out.png season(0..3)   every building side by side
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let s: usize = a[1].parse().unwrap();
    let mut p = art::canvas::Img::new(920, 480);
    for q in p.px.iter_mut() {
        *q = [0xff6aa850, 0xff5a9c48, 0xff9c9448, 0xffd8e0f0][s]
    }
    let (mut x, mut y, mut row) = (8, 8, 0);
    for k in [
        "farmhouse",
        "inn",
        "store",
        "museum",
        "clinic",
        "smithy",
        "carpenter",
        "ranch",
        "manor",
        "beachhut",
        "witchhut",
        "hermitage",
        "coop",
        "barn",
    ] {
        let (im, _) = art::build::building(k, 1, s, false).unwrap();
        if x + im.w > p.w {
            x = 8;
            y += row + 6;
            row = 0
        }
        p.blit(&im, x, y);
        x += im.w + 8;
        row = row.max(im.h);
    }
    p.save_png(a[0].as_ref(), 2).unwrap();
}
