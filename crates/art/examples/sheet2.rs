//! Sheets of icons, sprites and people to look over, written to `out`. No arguments.
use art::canvas::*;
use sim::data::*;
use sim::Dir;
fn main() {
    let out = std::path::Path::new("out");
    let mut bg = Img::new(400, 400);
    let g = rgb(0x7cbc50);
    bg.rect(0, 0, 400, 400, g);
    // icons
    let mut s = bg.clone();
    for (i, d) in DATA.items.iter().enumerate() {
        let im = art::items::icon(find(&d.id).unwrap());
        s.blit(&im, 4 + (i as i32 % 20) * 19, 4 + (i as i32 / 20) * 19)
    }
    s.save_png(&out.join("icons.png"), 3).unwrap();
    // buildings
    let mut s = Img::new(760, 460);
    s.rect(0, 0, 760, 460, g);
    let (mut x, mut y, mut mh) = (4, 4, 0);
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
        "hermitage",
        "coop",
        "barn",
    ] {
        let (im, _) = art::build::building(k, 1, 0, false).unwrap();
        if x + im.w > 756 {
            x = 4;
            y += mh + 4;
            mh = 0
        }
        s.blit(&im, x, y);
        x += im.w + 4;
        mh = mh.max(im.h);
    }
    s.save_png(&out.join("buildings.png"), 2).unwrap();
    // props
    let mut s = Img::new(560, 1300);
    s.rect(0, 0, 560, 1300, g);
    let (mut x, mut y, mut mh) = (2, 2, 0);
    let mut add = |im: &Img| {
        if x + im.w > 558 {
            x = 2;
            y += mh + 3;
            mh = 0
        }
        s.blit(im, x, y);
        x += im.w + 3;
        mh = mh.max(im.h)
    };
    for k in 0..10u8 {
        for v in 0..3 {
            add(&art::props::tree_top(k, 1, 0, v))
        }
    }
    for se in [0, 2, 3] {
        for k in 0..12u8 {
            add(&art::props::tree_top(k, se, 3, k as u32 % 3))
        }
    }
    for k in 0..7 {
        add(&art::props::tree_trunk(k));
        for st in 0..4 {
            add(&art::props::sapling(k, st, 0))
        }
    }
    for k in 0..10 {
        add(&art::props::rock(k, 0, 0))
    }
    for k in [
        "vesper_shrine",
        "shipbin",
        "well",
        "flowerbed",
        "sign",
        "lantern_tower",
        "board",
        "memorial",
        "bench",
        "swing",
        "slide",
        "stall",
        "lamppost",
        "flowers",
        "rail",
        "bush",
        "flame_shrine",
        "standing_stone",
        "mushring",
        "lilypad",
        "palm",
        "palmbush",
        "searock",
        "boat",
        "rowboat",
        "crates",
        "umbrella",
        "mine_gate",
        "telescope",
        "minecart",
        "boulder",
        "mineexit",
        "cavelight",
        "window",
        "painting",
        "hearth",
        "forge",
        "wallshelf",
        "shelf",
        "bookcase",
        "altar",
        "kitchen",
        "stove",
        "chair",
        "plant",
        "lamp",
        "anvil",
        "case",
        "trough",
        "cauldron",
        "cot",
        "bed",
        "bigbed",
        "desk",
        "wardrobe",
        "stairs",
    ] {
        add(&art::props::prop(k, 1, 0, 0, true, "inn"))
    }
    add(&art::props::prop("table", 201, 0, 0, false, "inn"));
    add(&art::props::prop("counter", 4, 0, 0, false, "inn"));
    for k in [
        "chest",
        "furnace",
        "preserves",
        "keg",
        "cheese_press",
        "mayo_maker",
        "loom",
        "mill",
        "bee_house",
        "seed_maker",
        "sprinkler",
        "scarecrow",
        "torch",
        "stone_path",
        "wood_path",
        "flower_pot",
        "moth_statue",
    ] {
        add(&art::props::machine(k, 0, true))
    }
    for k in ["twig", "stump", "bigstump", "dig", "crate", "ladder", "lever", "treasure", "fountain", "lift"] {
        add(&art::props::ground_obj(k, 0, false, 0))
    }
    for v in 0..3 {
        add(&art::props::weed(v, 0));
        add(&art::props::grass(v, 0))
    }
    s.save_png(&out.join("props.png"), 3).unwrap();
    // crops
    let mut s = Img::new(500, 460);
    s.rect(0, 0, 500, 460, rgb(0xb07c4c));
    for (i, c) in DATA.crops.iter().enumerate() {
        let n = c.stages.len();
        for st in 0..=n {
            let im = art::crops::crop(&c.form, c.item.key(), st, n, st == n, false, c.a, c.b, 0);
            s.blit(&im, (i as i32 % 4) * 124 + st as i32 * 21, (i as i32 / 4) * 40)
        }
    }
    s.save_png(&out.join("crops.png"), 4).unwrap();
    // critters
    let mut s = Img::new(420, 420);
    s.rect(0, 0, 420, 420, g);
    for (i, k) in sim::farm::ANIMALS.iter().enumerate() {
        for (j, (d, f, c, b)) in [
            (Dir::Right, 0, 0, false),
            (Dir::Right, 1, 1, false),
            (Dir::Down, 0, 2, false),
            (Dir::Up, 0, 3, false),
            (Dir::Right, 4, 0, false),
            (Dir::Right, 0, 0, true),
            (Dir::Down, 0, 1, true),
        ]
        .iter()
        .enumerate()
        {
            s.blit(&art::critters::animal(k.id, *c, *b, *d, *f), j as i32 * 34, i as i32 * 30)
        }
    }
    for (i, m) in sim::mine::MONSTERS.iter().enumerate() {
        for f in 0..2 {
            s.blit(
                &art::critters::monster(m.id, f),
                240 + (i as i32 % 2) * 68 + f as i32 * 34,
                (i as i32 / 2) * 34 + if i == 15 { 40 } else { 0 },
            )
        }
    }
    s.save_png(&out.join("critters.png"), 4).unwrap();
}
