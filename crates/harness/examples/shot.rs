//! Quick look: shot <out.png> <map> <x> <y> <season> <hour> [w h]
use game::{input::*, settings::*, *};
use sim::*;
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let n = |i: usize, d: f32| a.get(i).and_then(|s| s.parse().ok()).unwrap_or(d);
    let mut g = Game::new(Box::new(MemStore::default()));
    let mut w = World::new(5, "Robin", "Wickfield", Avatar::default());
    w.flags.insert("arrived".into());
    w.set_date(1, n(4, 0.0) as u32, 9);
    w.weather = Weather::Sun;
    w.min = n(5, 11.0) * 60.0;
    g.start(w, 0);
    g.w.schedule_npcs();
    g.w.p.map = MapId::from_key(&a[1]).unwrap();
    g.w.p.x = n(2, 40.0) * 16.0 + 8.0; g.w.p.y = n(3, 30.0) * 16.0 + 12.0;
    let mut i = Input::new(n(6, 1440.0) as i32, n(7, 810.0) as i32);
    for _ in 0..40 { g.update(&i); i.next(); }
    let im = art::draw::raster(&g.frame, &g.atlas.img, &g.view.ground);
    println!("{} quads, atlas {:.2}, {}x{}", g.frame.world.len(), g.atlas.used(), im.w, im.h);
    im.save_png(a[0].as_ref(), 2).unwrap();
}
