//! What Mr Varley leaves standing about the town while he waits for his answer.
use crate::map::*;
use crate::world::*;
use std::sync::LazyLock;

static PEGS: LazyLock<Vec<Prop>> = LazyLock::new(|| {
    let mut v = vec![];
    let mut put =
        |kind: &str, x, y, w, solid| v.push(Prop { kind: kind.into(), x, y, w, h: 1, solid, var: v.len() as u32, suite: 0 });
    put("mast", 113, 79, 1, true);
    put("billboard", 94, 78, 2, true);
    let spots = [(47, 46), (68, 46), (50, 81), (55, 81), (50, 85), (55, 85), (78, 80), (84, 83), (101, 84), (107, 84), (102, 73)];
    for (x, y) in spots {
        put("peg", x, y, 1, false)
    }
    v
});

impl World {
    /// His pegs, his billboard and his mast: gone again as soon as the town has said no.
    pub fn pegged_out(&self, m: MapId) -> impl Iterator<Item = &Prop> {
        let here = m == MapId::Town && self.flag("varley_here") && !self.flag("varley_over");
        let mast = self.flag("varley_mast");
        PEGS.iter().filter(move |p| here && (mast || p.kind != "mast"))
    }
}
