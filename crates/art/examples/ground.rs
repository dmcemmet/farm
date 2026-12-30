//! Everything that is set down or lies about on the ground, on grass and next to the farmer: `cargo run --release -p art --example ground OUT.png [SET]`.
use art::canvas::*;
use art::props::*;
fn main() {
    let set = std::env::args().nth(2).unwrap_or_default();
    let mut v: Vec<Img> = vec![art::chars::sprite(&sim::data::DATA.npcs[0].look, sim::Dir::Down, art::chars::Pose::Walk(0))];
    match set.as_str() {
        "found" => {
            for k in [
                "twig", "stump", "bigstump", "dig", "crate", "ladder", "lever", "treasure", "fountain", "lift", "cache0",
                "cache1", "cache2",
            ] {
                v.push(ground_obj(k, 0, false, 0))
            }
            v.extend((0..10).flat_map(|k| (0..2).map(move |n| rock(k, 0, n * 3))));
            v.extend((0..4).map(|k| weed(k, 0)));
            v.extend((0..4).map(|k| grass(k, 0)));
            v.extend((0..3).flat_map(|k| (0..4).map(move |s| sapling(k, s, 0))));
        }
        "forage" => {
            for d in sim::data::DATA.items.iter() {
                if grows(&d.shape) {
                    v.extend(gathered(d, 0))
                }
            }
        }
        "wild" => {
            for s in 0..4 {
                v.extend((0..4).map(|k| weed(k, s)));
                v.extend((0..4).map(|k| grass(k, s)));
                v.push(prop("fern", 0, s, 0, false, ""))
            }
        }
        "yard" => {
            for k in PROPS_OUT {
                v.push(prop(k, 1, 0, (*k == "mailbox") as u8, false, ""))
            }
        }
        _ => {
            for d in sim::data::DATA.items.iter().filter(|d| matches!(d.cat, sim::data::Cat::Machine | sim::data::Cat::Decor)) {
                v.push(machine(d.id.as_str(), 0, false));
                if d.cat == sim::data::Cat::Machine {
                    v.push(machine(d.id.as_str(), 1, true))
                }
            }
            v.extend((1..4).map(|k| machine("flower_pot", k, false)))
        }
    }
    let (wide, cw) = (12, if set == "yard" { 64 } else { 38 });
    let ch = if set == "yard" { 70 } else { 56 };
    let rows = v.len().div_ceil(wide) as i32;
    let mut o = Img::new(wide as i32 * cw, rows * ch);
    o.px.fill(rgb(0x7ab858));
    for (i, im) in v.iter().enumerate() {
        let (x, y) = ((i % wide) as i32 * cw + cw / 2, (i / wide) as i32 * ch + ch - 5);
        o.ell(x as f32, y as f32 - 1.0, im.w as f32 / 2.0, 2.6, rgb(0x5f9a48));
        o.blit(im, x - im.w / 2, y - im.h)
    }
    o.save_png(std::env::args().nth(1).unwrap().as_ref(), 4).unwrap()
}
const PROPS_OUT: &[&str] = &[
    "well",
    "barrels",
    "birdbath",
    "planter",
    "log",
    "haybale",
    "campfire",
    "lamppost",
    "shipbin",
    "woodpile",
    "board",
    "sign",
    "trough",
    "anvil",
    "cart",
    "bush",
    "hydrangea",
    "fern",
    "tallgrass",
    "wildflowers",
    "flowerbed",
    "hedge",
    "beachgrass",
    "bin",
    "postbox",
    "pump",
    "bicycle",
    "topiary",
    "mailbox",
    "bench",
    "crates",
    "stall",
    "fingerpost",
    "mine_gate",
    "headframe",
    "tramway",
    "pickrack",
    "orebay",
    "spoil",
    "lychgate",
    "keeper",
    "crypt",
];
