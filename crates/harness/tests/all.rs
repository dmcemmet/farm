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
fn almanac_is_current() {
    assert!(
        std::fs::read_to_string(almanac::path()).is_ok_and(|t| t.replace("\r\n", "\n") == almanac::text()),
        "run `cargo run --release -p harness -- docs`"
    );
}
