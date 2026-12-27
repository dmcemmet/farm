use harness::*;
use std::sync::Mutex;

const HELP: &str = "harness <command> [name..]
  shots     write pictures of scenes to out/shots
  golden    compare scenes with crates/harness/goldens; --bless accepts the current look
  play      scripted sessions with keyboard, mouse, touchpad and controller
  checks    checks on the artwork and layout
  gpu       compare the graphics card with the reference renderer
  bot       random input; --seeds N --frames N
  power     what the game costs to run
  docs      rewrite docs/ALMANAC.md and docs/img from the game
  all       everything except shots";

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let mut pat = vec![]; let mut it = a.iter().skip(1); while let Some(s) = it.next() { if s == "--seeds" || s == "--frames" { it.next(); } else if !s.starts_with("--") { pat.push(s.clone()) } }
    let opt = |k: &str, d: usize| a.iter().position(|s| s == k).and_then(|i| a.get(i + 1)?.parse().ok()).unwrap_or(d);
    let want = |n: &str| pat.is_empty() || pat.iter().any(|p| n.contains(p.as_str()));
    let bless = a.iter().any(|s| s == "--bless");
    let mut bad = 0;
    match a.first().map(|s| s.as_str()).unwrap_or("") {
        "shots" => { std::fs::create_dir_all("out/shots").unwrap(); each(&want, |n, f| { let r = f(); r.picture().save_png(format!("out/shots/{n}.png").as_ref(), 1).unwrap(); println!("{n}: {} world + {} interface quads, atlas {:.0}%", r.g.frame.world.len(), r.g.frame.ui.len(), r.g.atlas.used() * 100.0) }) }
        "golden" => bad += goldens(&want, bless),
        "play" => bad += list(scenarios::ALL, &want),
        "checks" => bad += list(checks::ALL, &want),
        "gpu" => bad += card(&want),
        "bot" => bad += bots(opt("--seeds", 8), opt("--frames", 6000)),
        "power" => power(),
        "furniture" => { std::fs::create_dir_all("out").unwrap(); furniture().save_png("out/furniture.png".as_ref(), 3).unwrap(); println!("out/furniture.png") }
        "docs" => almanac::write().unwrap(),
        "all" => { bad += list(scenarios::ALL, &want) + list(checks::ALL, &want) + goldens(&want, false) + card(&want) + bots(8, 4000); power() }
        _ => { println!("{HELP}"); return }
    }
    if bad > 0 { println!("\n{bad} failed"); std::process::exit(1) }
}
fn list(v: &[(&'static str, fn() -> Result<(), String>)], want: &(dyn Fn(&str) -> bool + Sync)) -> usize {
    let r = run_all(v, want);
    for (n, r) in &r { match r { Ok(()) => println!("ok    {n}"), Err(e) => println!("FAIL  {n}: {e}") } }
    r.iter().filter(|r| r.1.is_err()).count()
}
fn goldens(want: &(dyn Fn(&str) -> bool + Sync), bless: bool) -> usize {
    let bad = Mutex::new(vec![]);
    std::fs::create_dir_all(golden::dir()).unwrap(); std::fs::create_dir_all("out/golden").unwrap();
    each(want, |n, f| { if let Err(e) = golden::check(n, &f(), bless) { bad.lock().unwrap().push(e) } });
    let mut b = bad.into_inner().unwrap(); b.sort();
    for e in &b { println!("FAIL  {e}") }
    println!("{} pictures {}", scenes::SCENES.iter().filter(|s| want(s.0)).count(), if bless { "blessed" } else { "compared" });
    b.len()
}
fn card(want: &dyn Fn(&str) -> bool) -> usize {
    let mut g = match parity::open() { Ok(g) => g, Err(e) => { println!("skip  no graphics adapter: {e}"); return 0 } };
    println!("adapter: {} ({:?})", g.info.name, g.info.backend);
    let mut n = 0;
    for r in parity::run(&mut g, want) { match r { Ok(s) => println!("ok    {s}"), Err(e) => { n += 1; println!("FAIL  {e}") } } }
    n
}
fn bots(seeds: usize, frames: usize) -> usize {
    let v: Vec<_> = std::thread::scope(|s| { let h: Vec<_> = (0..seeds).map(|i| s.spawn(move || bot::mash(i as u64, frames))).collect(); h.into_iter().enumerate().map(|(i, h)| h.join().unwrap_or_else(|_| Err(format!("seed {i} crashed")))).collect() });
    for r in &v { match r { Ok(s) => println!("ok    {s}"), Err(e) => println!("FAIL  {e}") } }
    v.iter().filter(|r| r.is_err()).count()
}
fn power() {
    println!("\n| Situation | Updates/s | Pictures drawn/s | CPU per update | CPU load (one core) |\n|---|--:|--:|--:|--:|");
    for c in power::report() { println!("| {} | {:.0} | {:.0} | {:.2} ms | {:.1}% |", c.name, c.updates, c.shown, c.ms, c.updates * c.ms / 10.0) }
}

/// Every piece of indoor furniture side by side, wall things on a wall and the rest on boards.
fn furniture() -> art::canvas::Img {
    use art::{canvas::{rgb, tone, Img}, room};
    let mut kinds: Vec<(&str, u32, i32)> = vec![];
    for k in room::KINDS { let n = match *k { "bed" | "plant" => 5, "armchair" | "drawers" => 3, "portrait" => 7, "kitchen" | "pedestal" => 4, "basket" | "sidetable" | "desk" => 3, "crates" => 5, "table" => 4, _ => 1 }; for v in 0..n { kinds.push((k, match *k { "table" => [202, 302, 201, 101][v as usize] + v * 10000, "counter" => 4, "doorway" => 2, _ => v }, 0)) } }
    let (cw, ch, per) = (72, 74, 9); let rows = (kinds.len() as i32 + per - 1) / per;
    let mut im = Img::new(cw * per, ch * rows);
    for (n, (k, v, _)) in kinds.iter().enumerate() {
        let (x0, y0) = (n as i32 % per * cw, n as i32 / per * ch); let hung = room::hung(k);
        for y in 0..ch { for x in 0..cw { im.set(x0 + x, y0 + y, if x == 0 || y == 0 { rgb(0x3a2c28) } else if hung { rgb(0xe8d8b0) } else { tone(rgb(0xb88a58), if y % 7 == 0 { -0.9 } else { 0.0 }) }) } }
        if let Some(s) = room::piece(k, *v, 0, 0, false, "cottage") { im.blit(&s, x0 + cw / 2 - s.w / 2, y0 + ch - 6 - s.h) }
    }
    im
}
