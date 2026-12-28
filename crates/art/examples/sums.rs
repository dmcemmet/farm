//! A checksum of every sprite, one per line: run it before and after a change to the drawing code and compare.
use art::canvas::Img;
fn sum(i: &Img) -> u64 {
    i.px.iter().fold(i.w as u64, |a, &p| (a ^ p as u64).wrapping_mul(0x100_0000_01b3))
}
fn show(name: &str, f: impl FnOnce() -> Img + std::panic::UnwindSafe) {
    if let Ok(i) = std::panic::catch_unwind(f) {
        println!("{name} {:x}", sum(&i))
    }
}
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let names = std::fs::read_to_string(std::env::args().nth(1).expect("a file of prop names")).unwrap();
    for k in names.split_whitespace() {
        for style in ["", "inn", "manor", "witch", "stone", "clinic"] {
            for season in 0..4 {
                for var in [0, 1, 2, 3, 5, 202] {
                    for (f, lit) in [(0, false), (1, true)] {
                        show(&format!("{k} {style} s{season} v{var} f{f}"), || art::props::prop(k, var, season, f, lit, style));
                    }
                }
            }
        }
    }
    for i in 0..sim::DATA.items.len() {
        let id = sim::data::ItemId(i as u16);
        show(&format!("item {}", id.key()), || art::items::icon(id));
        show(&format!("machine {}", id.key()), || art::props::machine(id.key(), 1, true));
    }
    for a in 0..12u8 {
        for s in 0..4 {
            for v in 0..4 {
                let n = format!("{a} {s} {v}");
                show(&format!("top {n}"), || art::props::tree_top(a, s, v as u8, v));
                show(&format!("sapling {n}"), || art::props::sapling(a, v as u8, s));
                show(&format!("rock {n}"), || art::props::rock(a, s as u32, v));
                show(&format!("weed {n}"), || art::props::weed(a, s));
            }
        }
        show(&format!("trunk {a}"), || art::props::tree_trunk(a));
        show(&format!("soil {a}"), || art::props::soil(a, a % 2 == 0, a % 5, a % 4, a % 3 == 0));
        show(&format!("fence {a}"), || art::props::fence(a, 0x8a6040));
    }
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
        "tearoom",
        "school",
        "harbour",
        "netloft",
        "gablehouse",
        "bakery",
        "lamphouse",
        "hermitage",
        "coop",
        "barn",
    ] {
        for s in 0..4 {
            for v in 0..4 {
                show(&format!("house {k} {s} {v}"), || art::build::building(k, v, s, v % 2 == 1).unwrap().0);
            }
        }
    }
    use art::chars::{sprite, Pose};
    use sim::Dir;
    for n in &sim::DATA.npcs {
        for (d, dir) in [Dir::Down, Dir::Up, Dir::Left, Dir::Right].into_iter().enumerate() {
            for f in 0..4 {
                show(&format!("npc {} {d} walk{f}", n.id), || sprite(&n.look, dir, Pose::Walk(f)));
                show(&format!("npc {} {d} swing{f}", n.id), || sprite(&n.look, dir, Pose::Swing(f)));
            }
            show(&format!("npc {} {d} sit", n.id), || sprite(&n.look, dir, Pose::Sit));
            show(&format!("npc {} {d} hold", n.id), || sprite(&n.look, dir, Pose::Hold));
        }
        for m in ["", "happy", "sad", "surprised", "love", "angry"] {
            show(&format!("bust {} {m}", n.id), || art::bust::bust(&n.look, m));
        }
    }
    for (i, k) in sim::mine::MONSTERS.iter().enumerate() {
        for f in 0..4 {
            show(&format!("monster {i} {f}"), || art::critters::monster(k.id, f));
        }
    }
    for k in &sim::farm::ANIMALS {
        for f in 0..4 {
            for dir in [Dir::Down, Dir::Up, Dir::Left] {
                show(&format!("animal {} {f} {}", k.id, dir as u8), || art::critters::animal(k.id, f % 3, f == 3, dir, f));
            }
        }
    }
    for c in &sim::DATA.crops {
        let n = c.stages.len();
        for st in 0..=n {
            for v in 0..4 {
                show(&format!("crop {} {st} {v}", c.item.key()), || {
                    art::crops::crop(&c.form, c.item.key(), st, n, st == n, v == 3, c.a, c.b, v)
                });
            }
        }
    }
}
