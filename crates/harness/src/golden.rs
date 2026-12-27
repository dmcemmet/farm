//! Reference pictures: compare, explain, and re-bless on purpose.
use art::canvas::Img;
use std::path::PathBuf;

pub fn dir() -> PathBuf { PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("goldens") }
pub struct Diff { pub share: f32, pub worst: u32, pub picture: Img }
/// Share of pixels that differ noticeably. Floating-point noise differs a little between CPUs, so tiny shifts are allowed.
pub fn compare(a: &Img, b: &Img) -> Diff {
    if (a.w, a.h) != (b.w, b.h) { return Diff { share: 1.0, worst: 255, picture: a.clone() } }
    let mut p = Img::new(a.w, a.h);
    let (mut n, mut worst) = (0, 0);
    for i in 0..a.px.len() {
        let (x, y) = (a.px[i], b.px[i]);
        let d = [16, 8, 0].iter().map(|s| ((x >> s & 255) as i32 - (y >> s & 255) as i32).unsigned_abs()).max().unwrap();
        worst = worst.max(d);
        p.px[i] = if d > 12 { n += 1; 0xffff2060 } else { 0xff000000 | (x >> 2 & 0x3f3f3f) };
    }
    Diff { share: n as f32 / a.px.len() as f32, worst, picture: p }
}
pub fn load(p: &std::path::Path) -> Option<Img> {
    let mut d = png::Decoder::new(std::io::BufReader::new(std::fs::File::open(p).ok()?));
    d.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut r = d.read_info().ok()?;
    let mut buf = vec![0; r.output_buffer_size()?];
    let i = r.next_frame(&mut buf).ok()?;
    let k = i.color_type.samples();
    let mut im = Img::new(i.width as i32, i.height as i32);
    for (o, c) in im.px.iter_mut().zip(buf.chunks_exact(k)) { *o = 0xff000000 | (c[0] as u32) << 16 | (c[1.min(k - 1)] as u32) << 8 | c[2.min(k - 1)] as u32 }
    Some(im)
}
