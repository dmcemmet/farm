//! Skills, the perks they open, and the collection.
use super::*;

const SKILL_ICONS: [&str; 9] = ["turnip", "egg", "trout", "copper_ore", "slime_goo", "wood", "morel", "bread", "old_coin"];

/// Levels, and what the one pointed at is good for.
pub(super) fn skills(cx: &mut Cx, w: &mut World, b: R) -> Out {
    // which one the lines at the foot are about: the last one pointed at
    let about = key("skills", &[]);
    for i in 0..9 {
        let y = b.y + 1 + i as i32 * 17;
        let a = r(b.x + 2, y, b.w - 4, 17);
        let q = cx.area(key("skill", &[i as u32]), a);
        if q.hot {
            cx.lit(a);
            cx.focus.scroll.insert(about, i as i32);
        }
        cx.icon(it(SKILL_ICONS[i]), a.x + 2, y);
        let lv = w.p.level(i);
        cx.text(a.x + 22, y + 5, SKILLS[i], INK);
        for k in 0..10 {
            let on = k < lv;
            cx.fill(r(a.x + 100 + k as i32 * 12, y + 4, 10, 10), 0xff5f564b);
            cx.fill(
                r(a.x + 101 + k as i32 * 12, y + 5, 8, 8),
                if on {
                    if k == 4 || k == 9 {
                        0xffff8850
                    } else {
                        0xffffc858
                    }
                } else {
                    0xff282421
                },
            );
        }
        cx.text(a.x + 226, y + 5, &lv.to_string(), INK);
        let (lo, hi) = (if lv == 0 { 0 } else { XP_TABLE[lv as usize - 1] }, *XP_TABLE.get(lv as usize).unwrap_or(&XP_TABLE[9]));
        if lv < 10 {
            cx.bar(r(a.x + 242, y + 6, 60, 7), (w.p.xp[i] - lo) as f32 / (hi - lo) as f32, 0x68b8e0)
        }
        let ps: Vec<&Perk> = PERKS.iter().filter(|p| p.skill == i).collect();
        for (k, p) in ps.iter().enumerate() {
            cx.star(if w.p.perk(p.id) { 2 } else { 0 }, a.x + 316 + k as i32 * 10, y + 6);
            if !w.p.perk(p.id) {
                cx.fill(r(a.x + 318 + k as i32 * 10, y + 9, 3, 3), FAINT)
            }
        }
    }
    let i = *cx.focus.scroll.get(&about).unwrap_or(&0) as usize;
    let y = b.y + 9 * 17 + 5;
    cx.fill(r(b.x + 6, y, b.w - 12, 1), 0xff5f564b);
    for (k, p) in PERKS.iter().filter(|p| p.skill == i).enumerate() {
        let (y, have) = (y + 5 + k as i32 * 11, w.p.perk(p.id));
        cx.star(if have { 2 } else { 0 }, b.x + 8, y);
        if !have {
            cx.fill(r(b.x + 10, y + 3, 3, 3), FAINT)
        }
        let x = cx.text(b.x + 20, y, p.name, INK);
        cx.text(x.max(b.x + 116), y, p.desc, SOFT);
    }
    Out::Stay
}

pub use sim::quests::date;

/// The next festival, and when it is.
pub(super) fn next_fest(w: &World) -> Option<(String, String)> {
    let now = w.day % 112;
    DATA.fests.iter().map(|f| ((f.season as u32 * 28 + f.day - 1 + 112 - now) % 112, f)).min_by_key(|f| f.0).map(|(n, f)| {
        (
            f.name.clone(),
            format!(
                "{} {}, {} to {}, {}.{}",
                SEASONS[f.season],
                f.day,
                time(f.from),
                time(f.to),
                MapId::from_key(&f.map).map(|m| m.whereabouts()).unwrap_or_default(),
                match n {
                    0 => " That's today!".into(),
                    1 => " That's tomorrow.".into(),
                    n => format!(" In {n} days."),
                }
            ),
        )
    })
}

/// Everything you have ever had, and gaps where there is more to find.
pub(super) fn finds(cx: &mut Cx, w: &mut World, b: R, mem: &mut Mem) -> Out {
    let groups: [(&str, &[Cat]); 6] = [
        ("Farm", &[Cat::Crop, Cat::Fruit, Cat::Flower, Cat::Animal]),
        ("Wild", &[Cat::Forage, Cat::Resource, Cat::Monster]),
        ("Insects", &[Cat::Insect]),
        ("Fish", &[Cat::Fish]),
        ("Mine", &[Cat::Mineral, Cat::Ore, Cat::Bar, Cat::Gem, Cat::Artifact]),
        ("Made", &[Cat::Artisan, Cat::Dish]),
    ];
    for (i, g) in groups.iter().enumerate() {
        if cx.button_on(&format!("cg{i}"), r(b.x + 4 + i as i32 * 54, b.y + 2, 50, 15), g.0, mem.sub == i, true) {
            mem.sub = i
        }
    }
    let v: Vec<ItemId> = (0..DATA.items.len() as u16).map(ItemId).filter(|i| groups[mem.sub].1.contains(&i.def().cat)).collect();
    let have = v.iter().filter(|i| w.collection.contains_key(i.key())).count();
    cx.text_r(b.x2() - 6, b.y + 5, &format!("{have} of {}", v.len()), SOFT);
    let cols = (b.w - 6) / 21;
    for (k, i) in v.iter().enumerate() {
        let (x, y) = (b.x + 4 + k as i32 % cols * 21, b.y + 22 + k as i32 / cols * 21);
        if y + 20 > b.y2() {
            break;
        }
        let q = cx.area(key("cf", &[i.0 as u32]), r(x, y, 20, 20));
        cx.slot_bg(x, y, false, q.hot);
        cx.in_grid(r(x, y, 20, 20), q.hot);
        let s = cx.sprite("item", &[i.0 as u32], || art::items::icon(*i));
        let n = w.collection.get(i.key()).copied();
        if n.is_some() {
            cx.put(s, x + 2, y + 2)
        } else {
            cx.shade(*i, x + 2, y + 2)
        }
        if w.museum.contains(i.key()) {
            cx.star(2, x + 12, y + 1)
        }
        if q.hot {
            cx.tip = Some(match n {
                Some(n) => (i.def().name.clone(), format!("{}\nFound: {}", i.def().desc, n)),
                None => ("???".into(), hint_for(*i)),
            })
        }
    }
    Out::Stay
}

/// Where to look for something you haven't had yet.
pub(super) fn hint_for(i: ItemId) -> String {
    if let Some(f) = DATA.fish.iter().find(|f| f.item == i) {
        let s: Vec<_> = (0..4).filter(|k| f.seasons[*k]).map(|k| SEASONS[k]).collect();
        return format!("Swims near the {}. {}.", f.places.join(", "), s.join(", "));
    }
    if let Some(c) = crop_by_item(i) {
        let s: Vec<_> = (0..4).filter(|k| DATA.crops[c].seasons[*k]).map(|k| SEASONS[k]).collect();
        return format!("Grown in {}.", s.join(", "));
    }
    if let Some(b) = sim::bugs::BUGS.iter().find(|b| b.item == i) {
        let place = match b.places[0].as_str() {
            "wood" => "Among the trees.",
            "water" => "Over the water, near the bank.",
            "mine0" => "In the Upper Hollows.",
            "mine1" => "In the Tidal Caves.",
            "mine2" => "In Deeproot.",
            "mine3" => "In the Cinderways.",
            "mine4" => "In the Lantern Ruins.",
            _ => "Out in the open.",
        };
        if b.places[0].starts_with("mine") {
            return place.into();
        }
        let s: Vec<_> = (0..4).filter(|k| b.seasons[*k]).map(|k| SEASONS[k]).collect();
        let hour = if b.hours.0 >= 15 * 60 { " Towards evening." } else { "" };
        return format!("{place} {}.{hour}", s.join(", "));
    }
    let wild: Vec<_> = (0..4).filter(|k| sim::farm::FORAGE[*k].contains(&i.key())).map(|k| SEASONS[k]).collect();
    if !wild.is_empty() {
        return format!("Grows wild. {}.", wild.join(", "));
    }
    if sim::farm::FEN.iter().flatten().any(|k| *k == i.key()) {
        return "Grows in the fen.".into();
    }
    if sim::farm::SHORE.contains(&i.key()) {
        return "The tide leaves it on the beach.".into();
    }
    if i.key() == "star_stone" {
        return "They fall on one night in the summer.".into();
    }
    match i.def().cat {
        Cat::Artifact if sim::loot::BELOW.iter().any(|b| b.contains(&i.key())) => "Left behind in the mine.".into(),
        Cat::Artifact => "Under loose earth, or down in the mine.".into(),
        Cat::Dish => "Cook it.".into(),
        Cat::Artisan => "Made with a machine.".into(),
        Cat::Gem | Cat::Ore | Cat::Mineral => "Somewhere underground.".into(),
        Cat::Monster => "Dropped by something below.".into(),
        _ => "Undiscovered.".into(),
    }
}

/// What Vesper can teach you, a row to each skill.
pub(super) fn perks(cx: &mut Cx, w: &mut World, mem: &mut Mem) -> Out {
    let a = mid(cx, 372, 206);
    cx.window(a, "Vesper's Shrine");
    let b = a.inset(10);
    for (i, p) in PERKS.iter().enumerate() {
        let (sk, k) = (p.skill, i % 3);
        let (x, y) = (b.x + 78 + k as i32 * 26, b.y + 4 + sk as i32 * 18);
        if k == 0 {
            cx.icon(it(SKILL_ICONS[sk]), b.x, y);
            cx.text(b.x + 18, y + 5, SKILLS[sk], INK);
        }
        let q = cx.area(key("pk", &[i as u32]), r(x, y, 24, 17));
        let own = w.p.perk(p.id);
        let can = w.p.level(sk) >= p.level;
        cx.fill(r(x, y, 24, 17), if q.hot { 0xffd8bc84 } else { 0xff5f564b });
        cx.fill(
            r(x + 1, y + 1, 22, 15),
            if own {
                0xffc88838
            } else if can && w.p.essence >= p.cost {
                0xff5c7060
            } else if can {
                0xff464038
            } else {
                0xff282421
            },
        );
        if own {
            cx.star(2, x + 9, y + 5)
        } else if can {
            cx.text_mid(x + 12, y + 5, &p.cost.to_string(), INK)
        } else {
            cx.text_mid(x + 12, y + 5, &format!("L{}", p.level), SOFT)
        }
        if q.hot {
            mem.sel = i
        }
        if q.click {
            w.buy_perk(i);
        }
    }
    let x = b.x + 164;
    let dw = b.x2() - x - 2;
    cx.well(r(x, b.y + 4, dw, 110));
    let p = &PERKS[mem.sel.min(26)];
    cx.text(x + 7, b.y + 10, p.name, INK);
    let y = cx.para(x + 7, b.y + 24, dw - 14, p.desc, SOFT);
    cx.text(
        x + 7,
        y + 6,
        &format!("{} level {}", SKILLS[p.skill], p.level),
        if w.p.level(p.skill) >= p.level { GREEN } else { RED },
    );
    cx.text(x + 7, y + 18, &if w.p.perk(p.id) { "Learned".to_string() } else { format!("{} Essence", p.cost) }, BLUE);
    let e = it("moth_dust");
    cx.icon(e, x + 4, b.y + 118);
    cx.text(x + 22, b.y + 123, &format!("You carry {} Essence", w.p.essence), INK);
    cx.para(x + 4, b.y + 138, dw - 4, "'Tend things, and the light finds you.'", SOFT);
    foot(cx, a, b, &[(Act::Interact, "Learn"), (Act::Back, "Leave")])
}
