use harness::*;
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let pat = a.iter().skip(1).filter(|s| !s.starts_with("--")).cloned().collect::<Vec<_>>();
    let want = |n: &str| pat.is_empty() || pat.iter().any(|p| n.contains(p.as_str()));
    match a.first().map(|s| s.as_str()).unwrap_or("") {
        "shots" => {
            std::fs::create_dir_all("out/shots").unwrap();
            each(&want, |n, f| { let r = f(); r.picture().save_png(format!("out/shots/{n}.png").as_ref(), 2).unwrap(); println!("{n}: {} world + {} ui quads, atlas {:.0}%", r.g.frame.world.len(), r.g.frame.ui.len(), r.g.atlas.used() * 100.0) });
        }
        _ => println!("harness shots [name..]"),
    }
}

/// Run scenes across the machine's cores.
fn each(want: &(dyn Fn(&str) -> bool + Sync), f: impl Fn(&'static str, fn() -> Rig) + Sync) {
    let next = std::sync::atomic::AtomicUsize::new(0);
    let n = std::thread::available_parallelism().map_or(2, |n| n.get());
    std::thread::scope(|s| for _ in 0..n { s.spawn(|| while let Some((k, g)) = scenes::SCENES.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) { if want(k) { f(k, *g) } }); });
}
