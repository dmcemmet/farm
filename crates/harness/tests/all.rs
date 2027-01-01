//! `cargo test` runs the harness too, short of the parts that need a graphics card.
use harness::*;
fn pass(v: Vec<(&'static str, Result<(), String>)>) {
    let bad: Vec<_> = v.into_iter().filter_map(|(n, r)| r.err().map(|e| format!("{n}: {e}"))).collect();
    assert!(bad.is_empty(), "\n{}", bad.join("\n"))
}
#[test]
fn scripted_play() {
    pass(run_all(scenarios::ALL, &|_| true))
}
#[test]
fn pictures() {
    pass(run_all(checks::ALL, &|_| true))
}
#[test]
fn random_input() {
    for s in 0..4 {
        bot::mash(s, 600).unwrap();
    }
}
#[test]
fn wiki_is_current_and_its_links_lead_somewhere() {
    let bad = wiki::faults();
    assert!(bad.is_empty(), "run `cargo run --release -p harness -- docs`\n{}", bad.join("\n"));
}

/// Somebody who keeps up loses a little more health in each stretch of the mine than in the last, takes a little longer
/// over each monster, and gets by with any of the weapons they'd find there.
#[test]
fn the_mine_gets_harder_steadily() {
    use fight::*;
    let clad = |floor, arm, armour: Option<u8>| {
        let (tier, level) = fair(floor);
        fight(Kit { floor, arm, tier, level, armour: armour.unwrap_or(tier), hired: false }, 24)
    };
    let at = |floor, arm| clad(floor, arm, None);
    let mean = |b: u32| {
        let v = [4, 9, 14, 18].map(|f| at(b * 20 + f, "sword"));
        (v.iter().map(|x| x.lost).sum::<f32>() / 4.0, v.iter().map(|x| x.secs).sum::<f32>() / 4.0)
    };
    let v: Vec<(f32, f32)> = std::thread::scope(|s| {
        let h: Vec<_> = (0..5).map(|b| s.spawn(move || mean(b))).collect();
        h.into_iter().map(|h| h.join().unwrap()).collect()
    });
    assert!(v[0].0 < 15.0 && v[4].0 < 85.0, "{v:?}");
    for w in v.windows(2) {
        assert!(w[1].0 > w[0].0 + 1.0 && w[1].0 < w[0].0 + 28.0, "health lost and seconds a monster: {v:?}")
    }
    assert!(v.iter().all(|x| (1.2..4.5).contains(&x.1)), "{v:?}");
    // armour is worth its metal, going without it isn't the end, and the best of it doesn't make the bottom a stroll
    let deep = |a| [88, 94, 99].map(|f| clad(f, "sword", a)).iter().map(|b| b.lost).sum::<f32>() / 3.0;
    let (bare, fair, best) = (deep(Some(0)), deep(None), deep(Some(6)));
    assert!(
        bare < 105.0 && fair < bare * 0.8 && best < fair && best > 40.0,
        "{bare} bare, {fair} in plain armour, {best} in the best"
    );
    let end = clad(100, "sword", Some(6));
    assert!(end.lost > 100.0, "{end:?}");
    let slow: Vec<String> = sim::arms::BLADES
        .iter()
        .filter_map(|b| {
            let f = (b.biome * 20 + 12).min(94);
            let k = at(f, "sword").secs / at(f, b.id).secs;
            let top = if matches!(b.from, sim::arms::From::Gloam | sim::arms::From::Torsten) { 1.9 } else { 1.35 };
            (!(0.75..top).contains(&k)).then(|| format!("{} {k:.2}", b.id))
        })
        .collect();
    assert!(slow.is_empty(), "out of step with the sword: {slow:?}");
}
