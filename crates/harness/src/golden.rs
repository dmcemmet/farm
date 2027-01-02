//! Reference pictures: compare, explain, and re-bless on purpose.
use art::canvas::Img;
use std::path::PathBuf;

pub fn dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("goldens")
}
/// How far a picture is from the one on file.
pub struct Diff {
    /// How much of it differs, from 0 to 1.
    pub share: f32,
    /// The greatest difference in any one colour.
    pub worst: u32,
    pub picture: Img,
}
/// Share of pixels that differ noticeably. Floating-point noise differs a little between CPUs, so tiny shifts are allowed.
pub fn compare(a: &Img, b: &Img) -> Diff {
    if (a.w, a.h) != (b.w, b.h) {
        return Diff { share: 1.0, worst: 255, picture: a.clone() };
    }
    let mut p = Img::new(a.w, a.h);
    let (mut n, mut worst) = (0, 0);
    for i in 0..a.px.len() {
        let (x, y) = (a.px[i], b.px[i]);
        let d = [16, 8, 0].iter().map(|s| ((x >> s & 255) as i32 - (y >> s & 255) as i32).unsigned_abs()).max().unwrap();
        worst = worst.max(d);
        p.px[i] = if d > 12 {
            n += 1;
            0xffff2060
        } else {
            0xff000000 | (x >> 2 & 0x3f3f3f)
        };
    }
    Diff { share: n as f32 / a.px.len() as f32, worst, picture: p }
}
/// Reads a picture, whatever kind of PNG it is.
pub fn load(p: &std::path::Path) -> Option<Img> {
    let mut d = png::Decoder::new(std::io::BufReader::new(std::fs::File::open(p).ok()?));
    d.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut r = d.read_info().ok()?;
    let mut buf = vec![0; r.output_buffer_size()?];
    let i = r.next_frame(&mut buf).ok()?;
    let k = i.color_type.samples();
    let mut im = Img::new(i.width as i32, i.height as i32);
    for (o, c) in im.px.iter_mut().zip(buf.chunks_exact(k)) {
        *o = 0xff000000 | (c[0] as u32) << 16 | (c[1.min(k - 1)] as u32) << 8 | c[2.min(k - 1)] as u32
    }
    Some(im)
}
/// Compare a scene with its blessed picture, or make it the blessed one. Kept at game resolution.
pub fn check(n: &str, r: &crate::Rig, bless: bool) -> Result<(), String> {
    let a = art::draw::raster(&r.g.frame, &r.g.atlas.img, &r.g.view.ground);
    let p = dir().join(format!("{n}.png"));
    if bless {
        return a.save_png(&p, 1).map_err(|e| e.to_string());
    }
    let b = load(&p).ok_or_else(|| format!("{n}: no blessed picture; run `harness golden --bless {n}`"))?;
    let d = compare(&a, &b);
    if d.share <= 0.005 {
        return Ok(());
    }
    let _ = std::fs::create_dir_all("out/golden");
    let _ = d.picture.save_png(format!("out/golden/{n}-diff.png").as_ref(), 2);
    let _ = a.save_png(format!("out/golden/{n}-now.png").as_ref(), 2);
    Err(format!("{n}: {:.1}% of pixels changed; see out/golden/{n}-diff.png", d.share * 100.0))
}
