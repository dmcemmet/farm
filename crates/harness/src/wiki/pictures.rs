//! Every picture in the docs: scenes, the cast, and the wiki's small ones.
use super::*;
use art::canvas::rgb;
use sim::Dir;
use std::path::Path;

/// Scenes the README, the docs and the wiki show.
pub const PICTURES: &[&str] = &[
    "title",
    "title_create",
    "title_create_clothes",
    "sample_spring",
    "sample_summer",
    "sample_fall",
    "sample_winter",
    "farm_orchard",
    "farm_pasture",
    "farmhouse",
    "cellar",
    "greenhouse",
    "storehouse",
    "workshed",
    "plots",
    "home_grand",
    "arrange_hold",
    "town_square",
    "town_quay",
    "town_headland",
    "tearoom",
    "school",
    "ruin_tearoom",
    "farm_ruins",
    "raise_bakery",
    "town_bakery",
    "town_bandstand",
    "ui_radio",
    "ui_works",
    "town_market",
    "town_lantern",
    "town_night",
    "forest_pond",
    "town_river_dusk",
    "dusk_summer",
    "dusk_winter",
    "cut_flood",
    "inn",
    "inn_friday",
    "ui_notices",
    "forest_hut",
    "beach",
    "mountain",
    "mine_1",
    "mine_deep",
    "mine_3",
    "mine_4",
    "mine_5",
    "fight_fire",
    "fight_wand",
    "fishing",
    "talk",
    "festival",
    "festival_lights",
    "festival_stars",
    "controls_keys",
    "controls_xbox",
    "controls_valley",
    "old_crops",
    "menu_bag",
    "menu_people",
    "menu_skills",
    "map_town",
    "ui_shop",
    "deck_play",
    "ui_board",
    "mine_loot",
    "festival_starfeast",
    "coop",
    "barn",
    "inn_up",
    "store",
    "smithy",
    "carpenter",
    "clinic",
    "museum",
    "museum_relics",
    "museum_stones",
    "museum_fish",
    "museum_flora",
    "museum_insects",
    "ui_museum",
    "bugs_day",
    "bugs_night",
    "bugs_snow",
    "manor",
    "ranch",
    "beachhut",
    "witchhut",
    "hermitage",
    "harbour",
    "netloft",
    "gablehouse",
    "lamphouse",
    "bakery",
    "postoffice",
    "teeth",
    "aboard",
    "vault",
    "lodge",
    "temple",
    "lamplighter",
    "florist",
    "florist_outside",
    "camp",
    "tent",
    "hush_court",
    "fen_bell",
    "fen_ice",
    "stilts",
    "bluedoor",
    "withys",
    "hill_lane",
    "hill_fall",
    "presshouse",
    "scene_hill_frost",
    "scene_late_brollies",
    "reed_north",
    "supper_bram",
    "gate_turn",
    "rounds",
    "school_five",
    "scene_hole",
    "reed_ice",
    "sluice_low",
    "eel_rise",
    "fen_low",
    "listening",
    "heat_farm",
    "scene_hat",
];

const TWICE: i32 = 2;

/// The little pictures beside names: one for every item, person, crop, animal, monster, tree, sprinkler and house.
fn small(dir: &Path) -> std::io::Result<()> {
    let save = |im: &Img, name: String, k: i32| im.save_png(&dir.join(name + ".png"), k);
    for d in &DATA.items {
        save(&art::items::icon(it(&d.id)), format!("items/{}", d.id), 3)?
    }
    for (i, p) in DATA.npcs.iter().enumerate() {
        let q = art::bust::portrait(&p.look, "", 2);
        let mut im = Img::new(q.w, q.h);
        im.px.fill(BACKDROPS[i % 4]);
        lay(&mut im, &q, 0, 0, 1);
        save(&im, format!("people/{}", p.id), 1)?
    }
    for c in &DATA.crops {
        // every stage on a strip of dug earth, then the ways it can turn out
        let n = c.stages.len();
        let mut im = Img::new(20 * 8, 34);
        for st in 0..=7 {
            let (at, v) = if st < n { (st, 0) } else { (n, st - n) };
            if st > n + 2 {
                break;
            }
            im.blit(&art::crops::crop(&c.form, c.item.key(), at, n, at == n, false, c.a, c.b, v as u32), 2 + st as i32 * 20, 0)
        }
        let top = im.px.iter().position(|p| *p != 0).unwrap_or(0) as i32 / im.w - 3;
        let mut bed = Img::new(20 * 8, im.h - top);
        bed.px.fill(rgb(0x8a6448));
        bed.blit(&im, 0, -top);
        save(&bed, format!("crops/{}", c.item.key()), TWICE)?
    }
    for a in &sim::farm::ANIMALS {
        let n = a.coats.len() as i32;
        let mut im = Img::new(32 * n, 28);
        for k in 0..n {
            im.blit(&art::critters::animal(a.id, k as u8, false, Dir::Right, 0), k * 32, 0)
        }
        save(&im, format!("animals/{}", a.id), TWICE)?
    }
    for m in &sim::mine::MONSTERS {
        save(&art::critters::monster(m.id, 0), format!("monsters/{}", m.id), TWICE)?
    }
    for (k, (name, season)) in sim::world::FRUIT_TREES.iter().enumerate() {
        save(&tree(10 + k as u8, *season, 3), format!("trees/{name}"), TWICE)?
    }
    let mut im = Img::new(66 * 10, 200);
    for (row, season) in [1, 2].into_iter().enumerate() {
        for k in 0..10 {
            let t = tree(k, season, 0);
            im.blit(&t, k as i32 * 66 + (66 - t.w) / 2, (row as i32 + 1) * 100 - t.h)
        }
    }
    save(&im, "trees/wild".into(), 1)?;
    for d in DATA.items.iter().filter(|d| d.id.starts_with("sprinkler")) {
        let mut im = Img::new(11 * 10 + 1, 11 * 10 + 1);
        im.px.fill(rgb(0x5c4434));
        let wet = sim::farm::sprinkled(&d.id, (5, 5));
        for (x, y) in (0..121).map(|i| (i % 11, i / 11)) {
            let c = if (x, y) == (5, 5) {
                0x2e2620
            } else if wet.contains(&(x, y)) {
                0x6fa3a8
            } else {
                0xb48a62
            };
            im.rect(x * 10 + 1, y * 10 + 1, 9, 9, rgb(c))
        }
        save(&im, format!("sprinklers/{}", d.id), 1)?
    }
    for s in &sim::home::SUITES {
        // a bedside, a table laid for one, and somewhere to read
        let mut im = Img::new(214, 62);
        let mut x = 2;
        for (k, v) in
            [("bigbed", 1), ("nightstand", 0), ("wardrobe", 0), ("dresser", 0), ("bookcase", 0), ("sofa", 0), ("lamp", 0)]
        {
            let p = art::props::prop(k, v, 0, 0, false, s.id);
            im.blit(&p, x, im.h - 2 - p.h);
            x += p.w + 2
        }
        save(&im, format!("suites/{}", s.id), TWICE)?
    }
    for k in village::HOUSES {
        let (im, _) = art::build::building(k, 0, 1, false).unwrap_or_else(|| panic!("wiki: no drawing of the {k}"));
        save(&im, format!("houses/{k}"), TWICE)?
    }
    Ok(())
}
/// A grown tree, crown and trunk together, as the farm shows it.
fn tree(kind: u8, season: usize, fruit: u8) -> Img {
    let (top, trunk) = (art::props::tree_top(kind, season, fruit, 0), art::props::tree_trunk(kind));
    let up = if kind == 4 { 6 } else { 20 };
    let mut im = Img::new(top.w.max(28), top.h + up);
    im.blit(&trunk, im.w / 2 - 14, im.h - 30);
    im.blit(&top, (im.w - top.w) / 2, 0);
    im
}
/// The plain colours behind a portrait.
const BACKDROPS: [u32; 4] = [0xff8f9c86, 0xffb8a27c, 0xff8c949c, 0xffb0917f];

pub fn write() -> std::io::Result<()> {
    let dir = super::dir().join("../img");
    std::fs::create_dir_all(&dir)?;
    small(&super::dir().join("img"))?;
    // a page nobody writes any more goes too
    for f in [super::dir(), super::dir().join("villagers")] {
        for e in std::fs::read_dir(&f).into_iter().flatten().flatten() {
            if e.path().extension().is_some_and(|x| x == "md") {
                std::fs::remove_file(e.path())?
            }
        }
    }
    std::fs::create_dir_all(super::dir().join("villagers"))?;
    for (f, t) in pages() {
        std::fs::write(super::dir().join(f), t)?
    }
    each(&|n| PICTURES.contains(&n), |n, f| f().picture().save_png(&dir.join(format!("{n}.png")), 1).unwrap());
    // what menus and docks show
    let m = art::bust::portrait(&DATA.npcs[0].look, "happy", 1).crop(14, 4, 64, 64);
    m.save_png(&dir.join("icon.png"), 4)?;
    // the cast
    let n = DATA.npcs.len() as i32;
    let (c, s) = (9, 192);
    let mut im = Img::new(c * (s + 6) + 6, (n + c - 1) / c * (s + 6) + 6);
    im.px.fill(0xff2a2622);
    for (i, p) in DATA.npcs.iter().enumerate() {
        let i = i as i32;
        let (x, y) = (6 + i % c * (s + 6), 6 + i / c * (s + 6));
        im.rect(x, y, s, s, BACKDROPS[i as usize % 4]);
        let q = art::bust::portrait(&p.look, if i % 3 == 1 { "happy" } else { "" }, 2);
        lay(&mut im, &q, x, y, 1)
    }
    im.save_png(&dir.join("cast.png"), 1)?;
    // the cupboard
    let v: Vec<_> = DATA.items.iter().collect();
    let c = 32;
    let s = 38;
    let mut im = Img::new(c * s, (v.len() as i32 + c - 1) / c * s);
    im.px.fill(0xff2a2622);
    for (i, d) in v.iter().enumerate() {
        let q = art::items::icon(it(&d.id));
        let (x, y) = (i as i32 % c * s, i as i32 / c * s);
        lay(&mut im, &q, x + (s - q.w * 2) / 2, y + (s - q.h * 2) / 2, 2)
    }
    im.save_png(&dir.join("items.png"), 1)
}
fn lay(im: &mut Img, q: &Img, x: i32, y: i32, k: i32) {
    for v in 0..q.h * k {
        for u in 0..q.w * k {
            let c = q.get(u / k, v / k);
            let a = (c >> 24) as f32 / 255.0;
            if a > 0.0 {
                let b = im.get(x + u, y + v);
                im.set(x + u, y + v, art::canvas::mix(b, c | 0xff000000, a))
            }
        }
    }
}
