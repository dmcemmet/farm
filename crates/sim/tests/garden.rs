//! What a farmer puts up only because it looks nice.
use sim::data::*;
use sim::map::MapId::Farm;
use sim::world::*;

const ALL: [&str; 13] = [
    "white_fence",
    "box_hedge",
    "topiary_tree",
    "flower_trough",
    "rose_arch",
    "bird_bath",
    "garden_sundial",
    "garden_gnome",
    "pinwheel",
    "garden_lantern",
    "garden_fountain",
    "brick_path",
    "stepping_path",
];

#[test]
fn every_piece_can_be_had() {
    let w = World::new(1, "Robin", "Wickfield", Avatar::default());
    let sold: Vec<String> = w.shop_stock("florist").iter().map(|s| s.0.id.key().to_string()).collect();
    for k in ALL {
        assert!(sold.iter().any(|s| s == k) || DATA.recipes.iter().any(|r| r.out == it(k)), "nobody makes or sells {k}")
    }
}

#[test]
fn nothing_made_sells_for_more_than_it_cost() {
    for r in DATA.recipes.iter().filter(|r| ALL.contains(&r.out.key())) {
        let cost: i32 = r.needs.iter().map(|n| if let Ingr::Item(i, k) = n { i.def().price as i32 * *k as i32 } else { 0 }).sum();
        let worth = r.out.def().price as i32 * r.n as i32;
        assert!(worth <= cost * 3 / 2 + 20, "{} is a way to print money: {worth}g out of {cost}g", r.out.key())
    }
}

#[test]
fn you_walk_on_the_paths_and_under_the_arch() {
    for k in ALL {
        let through = k.ends_with("_path") || k == "rose_arch";
        assert_eq!(Obj::Deco(it(k)).solid(), !through, "{k}")
    }
}

#[test]
fn a_gnome_has_something_to_think_about() {
    let mut w = World::new(1, "Robin", "Wickfield", Avatar::default());
    let (x, y) = w.p.tile();
    w.p.map = Farm;
    w.remove(Farm, x, y);
    w.put(Farm, x, y, Obj::Deco(it("garden_gnome")));
    assert_eq!(w.hint((x, y)).as_deref(), Some("Look"))
}
