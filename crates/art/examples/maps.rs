//! Whole maps, one picture each: no arguments.
use sim::map::*;
fn main() {
    for (id, s) in [
        (MapId::Farm, 0),
        (MapId::Town, 0),
        (MapId::Forest, 2),
        (MapId::Beach, 1),
        (MapId::Cove, 1),
        (MapId::Lodge, 0),
        (MapId::Crypt, 0),
        (MapId::Wreck, 0),
        (MapId::Mountain, 3),
        (MapId::Inn, 0),
        (MapId::Museum, 0),
    ] {
        let t = std::time::Instant::now();
        let g = art::terrain::bake(static_map(id), s);
        println!("{} {:?}", id.key(), t.elapsed());
        g.save_png(format!("out/map_{}.png", id.key()).as_ref(), 1).unwrap();
    }
}
