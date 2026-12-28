//! Does the graphics card draw what the reference renderer says it should?
use crate::*;
use gpu::Gpu;

pub fn open() -> Result<Gpu, String> {
    Gpu::new(&gpu::instance(), None, false)
}
fn check(g: &mut Gpu, r: &mut Rig, n: &str) -> Result<u32, String> {
    g.upload(&mut r.g.atlas, &r.g.view.ground, r.g.view.ground_id);
    let a = r.picture();
    let b = g.picture(&r.g.frame, a.w as u32, a.h as u32);
    let d = golden::compare(&a, &b);
    if d.share > 0.0005 {
        let _ = std::fs::create_dir_all("out/parity");
        let _ = d.picture.save_png(format!("out/parity/{n}.png").as_ref(), 1);
        let _ = b.save_png(format!("out/parity/{n}-gpu.png").as_ref(), 1);
        return Err(format!("{n}: {:.2}% of pixels differ", d.share * 100.0));
    }
    Ok(d.worst)
}
/// Every scene, then one long session through a single upload path, the way the real app does it.
pub fn run(g: &mut Gpu, want: &dyn Fn(&str) -> bool) -> Vec<Result<String, String>> {
    let mut out = vec![];
    for (n, f) in scenes::SCENES {
        if want(n) {
            out.push(check(g, &mut f(), n).map(|w| format!("{n}: worst channel off by {w}")))
        }
    }
    if want("session") {
        let mut r = Rig::new(1280, 720);
        let mut stop = |r: &mut Rig, n: &str| out.push(check(g, r, n).map(|w| format!("{n}: worst channel off by {w}")));
        r.run(30);
        stop(&mut r, "session-title");
        r.g.start(World::new(3, "Robin", "Wickfield", Avatar::default()), 0);
        r.g.w.flags.insert("arrived".into());
        r.g.w.scene = None;
        r.run(40);
        stop(&mut r, "session-house");
        r = r.at(MapId::Farm, 47, 23, Dir::Down);
        r.run(40);
        stop(&mut r, "session-farm");
        r.open(Menu::Bag(Tab::People));
        stop(&mut r, "session-people");
        r.g.menu = None;
        r.i.screen = (1920, 1080);
        r = r.at(MapId::Town, 60, 45, Dir::Down);
        r.g.w.min = 1290.0;
        r.run(40);
        stop(&mut r, "session-town-night");
        r.g.w.enter_floor(46);
        r.run(40);
        stop(&mut r, "session-mine");
    }
    out
}
