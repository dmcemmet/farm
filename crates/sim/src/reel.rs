//! Every scene in the story by its name, and a world made up to play any one of them in.
use crate::data::EventDef;
use crate::map::MapId;
use crate::world::*;
use crate::*;

/// What each scene is called.
pub const TITLES: [(&str, &str); 140] = [
    ("arrival", "Arrival"),
    ("vesper_wakes", "Vesper Wakes"),
    ("works_begin", "The Argument in the Square"),
    ("built_barn", "The Barn Stands"),
    ("built_lamps", "Lamps Lit"),
    ("built_fountain", "Water in the Square"),
    ("built_tearoom", "Wren Comes Home"),
    ("built_school", "The School Bell"),
    ("built_netloft", "The Rudds Come Home"),
    ("built_museum", "No More Buckets"),
    ("built_harbour", "Open for Ships"),
    ("built_gablehouse", "The Shutters Open"),
    ("built_bakery", "First Loaves"),
    ("built_bandstand", "First Music"),
    ("mine_opens", "The Mine Gate"),
    ("flame_root", "The Rooted Flame"),
    ("flame_tide", "The Tidal Flame"),
    ("flame_ember", "The Ember Flame"),
    ("flame_frost", "The Frost Flame"),
    ("isolde", "The Hundredth Floor"),
    ("rekindling", "Rekindling"),
    ("maren_2", "The Lean"),
    ("maren_6", "Two Lamps"),
    ("rowan_2", "The Owl"),
    ("rowan_6", "Ilse's Bench"),
    ("sable_2", "Better Than a Fence"),
    ("sable_6", "The Gap in the Sky"),
    ("toby_2", "Char Loaf"),
    ("toby_6", "The City Letter"),
    ("juniper_2", "Goblet or Egg Cup"),
    ("juniper_6", "The Bottom Line"),
    ("caspian_2", "Requests"),
    ("caspian_6", "A Letter from His Sister"),
    ("linnea_2", "Most of a Fence"),
    ("linnea_6", "Somebody Makes the Doctor Tea"),
    ("emeric_2", "Fancy Hinge"),
    ("emeric_6", "The Hot Springs"),
    ("wedding", "The Wedding"),
    ("meteor", "Falling Star"),
    ("aurora", "Northern Lights"),
    ("gloam_night", "The Dark at the End of the Lane"),
    ("isolde_visit", "Isolde Visits"),
    ("year3", "Something in the Attic"),
    ("ottilie_4", "Counting Ships"),
    ("finn_4", "The Noise"),
    ("tamsin_4", "The Tally"),
    ("the_night", "The Night"),
    ("letter", "Barnaby's Letter"),
    ("roll_signed", "Forty-One Names"),
    ("ships_return", "A Ship"),
    ("the_flood", "The Flood"),
    ("the_road", "The Straight Road"),
    ("road_bends", "Eleven Minutes"),
    ("barnaby_steps_down", "The Short Speech"),
    ("election", "The Count"),
    ("homecoming", "The Marlows"),
    ("drought", "Half a Bucket"),
    ("rain_comes", "Ordinary Grey"),
    ("ninety", "Hesper Is Ninety"),
    ("send_off", "All Aboard"),
    ("varley_comes", "A Gentleman with Drawings"),
    ("varley_offer", "Thirty Thousand"),
    ("varley_night", "The Wrong Light"),
    ("varley_vote", "All Those in Favour"),
    ("varley_stone", "By the Light"),
    ("vault_light", "The Lamp by the Gate"),
    ("vault_open", "There Is Still Room"),
    ("vault_family", "A Good One"),
    ("temple_found", "Lime on Your Boots"),
    ("temple_bell", "That's Enough, Alder"),
    ("gideon_comes", "A Night or Two"),
    ("wood_quiet", "In the Middle of a Word"),
    ("hush_opens", "All It Wanted Was Manners"),
    ("hush_found", "No Handle"),
    ("hunter_comes", "Bread, Mostly"),
    ("hunter_fire", "Heel First"),
    ("hunter_name", "Two Cats on One Wall"),
    ("hunter_brew", "Stir Until You Are Sorry"),
    ("hunter_down", "Forty-One Steps"),
    ("unsaid_end", "How Are You?"),
    ("hunter_sword", "A Blanket, Six Winters"),
    ("hunter_goes", "The Mare Likes the Clearing"),
    ("hunter_stays", "The Sheets Were Already On"),
    ("hunter_talk1", "Always a Chair Free"),
    ("hunter_talk2", "Eleven Swords"),
    ("hunter_talk3", "A Good Step"),
    ("hunter_talk4", "Page Two Hundred"),
    ("morwen_talk1", "The Man in the Box"),
    ("morwen_talk2", "Out of the Wall"),
    ("morwen_talk3", "Ladle, or Possibly a Weapon"),
    ("morwen_talk4", "Four Coins, Washed"),
    ("morwen_talk5", "What We Had for Lunch"),
    ("hunter_hire", "Until You Sleep"),
    ("hush_hat", "I Hope She Is Tall"),
    ("wren_percival", "One and One"),
    ("roll_again", "The Roll, Again"),
    ("fen_bell", "Three, and a Rest"),
    ("fen_opens", "The Knot"),
    ("fen_found", "Milk in a Pan"),
    ("fen_ice", "Friday Eels"),
    ("fen_lamps", "Somebody Rang for a Boat"),
    ("fen_inn", "The Other Half of the Tune"),
    ("sluice_cracks", "A Brick from the Lambs'"),
    ("sluice_low", "They Go All the Way Down"),
    ("reed_begins", "A Chair in the Mud"),
    ("built_reed_green", "Keep Off"),
    ("built_reed_blue", "Put It Down, Son"),
    ("built_reed_withy", "Bend Your Knees"),
    ("built_reed_chapel", "E Flat"),
    ("built_reed_oake", "The Hatch"),
    ("built_reed_rest", "Thirty-One of Us"),
    ("page_1", "A Bucket for Company"),
    ("page_2", "The Soft Place by the Door"),
    ("page_3", "The Window That Looks at the Tower"),
    ("page_4", "Too Big a Fire for One"),
    ("page_5", "What She Told the Hen"),
    ("page_6", "Six Things to Do"),
    ("silas_rounds", "Mr Penn's Pole"),
    ("reed_school", "Five at Their Desks"),
    ("hole_begins", "A Committee for the Hole"),
    ("hole_ends", "Mind the Hole"),
    ("nettie_count", "Sixty-Two and a Dog"),
    ("fifth_ship", "Not Lost"),
    ("late_gertrude", "Gertrude Goes Cold"),
    ("late_first_light", "Down for Tuesdays"),
    ("late_dull", "The Other Side of the Gate"),
    ("late_umbrellas", "Who Loses a Trombone?"),
    ("late_bend", "Plimm's Bend"),
    ("late_case", "Three Places"),
    ("hill_comes", "Eleven Terraces, Productive"),
    ("hill_goat", "Not in the Deed"),
    ("hill_planted", "Sixty-Six"),
    ("built_press", "Claimed"),
    ("hill_cave", "A Yard Missing"),
    ("hill_shared", "The Other Vane"),
    ("hill_frost", "Every Lamp in the Town"),
    ("hill_picking", "Both Feet"),
    ("hill_vinegar", "Number One"),
    ("hill_good", "Number Two"),
    ("hill_deed", "Lived In"),
];
pub fn title(id: &str) -> &'static str {
    TITLES.iter().find(|t| t.0 == id).unwrap_or_else(|| panic!("scene {id} has no name")).1
}
/// The parts of the story, in the order that they're told.
pub const PARTS: [&str; 13] = [
    "The Lantern",
    "The matter of Mr Varley",
    "The lamp by the gate",
    "The Keepers Below",
    "What the wood was keeping",
    "The man with two swords",
    "Nine lights",
    "Sixty-six steps",
    "Ten years",
    "The long middle",
    "People",
    "The town mended",
    "Now and then",
];
/// Which of them a scene belongs to.
pub fn part(e: &EventDef) -> &'static str {
    let has = |e: &EventDef, k: &str| e.conds.iter().any(|c| c[0] == k);
    let flag = |e: &EventDef, f: &str| e.conds.iter().any(|c| c.get(1).is_some_and(|a| a.starts_with(f)));
    if e.id.starts_with("page_")
        || e.id.starts_with("hole_")
        || matches!(e.id.as_str(), "silas_rounds" | "nettie_count" | "fifth_ship")
    {
        "The long middle"
    } else if e.id.starts_with("varley") {
        "The matter of Mr Varley"
    } else if e.id.starts_with("vault") {
        "The lamp by the gate"
    } else if e.id.starts_with("temple") {
        "The Keepers Below"
    } else if e.id.starts_with("hush") || e.id == "wood_quiet" {
        "What the wood was keeping"
    } else if e.id.starts_with("hunter") || e.id.starts_with("morwen") || e.id == "unsaid_end" {
        "The man with two swords"
    } else if e.id.starts_with("fen_") {
        "Nine lights"
    } else if e.id.starts_with("hill_") || e.id == "built_press" {
        "Sixty-six steps"
    } else if has(e, "hearts") {
        "People"
    } else if flag(e, "built_") {
        "The town mended"
    } else if e.id == "the_night" || has(e, "after") || has(e, "seen") || has(e, "ch") {
        "Ten years"
    } else if matches!(e.id.as_str(), "wedding" | "meteor" | "aurora" | "gloam_night" | "isolde_visit" | "year3") {
        "Now and then"
    } else {
        "The Lantern"
    }
}

/// A world for watching one scene in: the right place on the right sort of day, with whatever has to have happened first.
/// Nothing that comes of it is kept.
pub fn stage(id: &str) -> World {
    let e = DATA.events.iter().find(|e| e.id == id).expect("a scene");
    let get = |k: &str| e.conds.iter().find(|c| c[0] == k).and_then(|c| c.get(1)).map(|s| s.as_str());
    let num = |k: &str| get(k).and_then(|s| s.parse::<u32>().ok());
    let mut w = World::new(5, "Robin", "Wickfield", Avatar::default());
    w.outfit();
    w.flags.extend(["arrived", "vesper_met", "lantern_lit", "isolde_free"].map(String::from));
    for c in &e.conds {
        match c[0].as_str() {
            "flag" => _ = w.flags.insert(c[1].clone()),
            "noflag" => _ = w.flags.remove(&c[1]),
            _ => {}
        }
    }
    for e in &DATA.events {
        w.seen_events.insert(e.id.clone());
    }
    w.finish_works(&[]);
    let season = get("season").and_then(|s| ["spring", "summer", "fall", "winter"].iter().position(|k| *k == s)).unwrap_or(0);
    w.day = match num("after") {
        Some(d) => d + 1,
        None => {
            let late = num("year>=")
                .unwrap_or(1)
                .max(if e.id.starts_with("hu") || e.id.starts_with("morwen") || e.id == "unsaid_end" { 2 } else { 1 });
            (late - 1) * 112 + season as u32 * 28 + num("day>=").unwrap_or(9).max(9)
        }
    };
    w.weather = if w.season() == 3 { Weather::Snow } else { Weather::Sun };
    if part(e) == "Sixty-six steps" {
        let rows = match id {
            "hill_comes" => 0,
            "hill_goat" => 1,
            "hill_planted" | "built_press" | "hill_cave" | "hill_shared" => 3,
            "hill_good" | "hill_deed" => 11,
            _ => 7,
        };
        w.day += if rows < 5 { 224 } else { 448 };
        w.finish_hill(rows);
        if id == "hill_goat" {
            w.hill.rows[0].planted = None
        }
        if matches!(id, "hill_comes" | "hill_goat" | "hill_planted") {
            w.works.remove("press");
            w.flags.remove("built_press");
        }
    }
    let hour = get("hour").and_then(|h| h.split('-').next()).and_then(|h| h.parse::<f32>().ok());
    w.min = hour.map_or(11.0, |h| h.max(7.0) + 1.0) * 60.0;
    if e.id == "hole_ends" {
        w.flags.insert("hole_dug".into());
    }
    if e.id.starts_with("hunter") && e.id != "hunter_comes" {
        w.flags.insert("hunter_here".into());
    }
    w.stats.insert("fiance".into(), 1);
    let map = get("map").and_then(|k| crate::map::STATIC_MAPS.iter().find(|m| m.key() == k)).copied().unwrap_or(MapId::Farm);
    let (x, y) = match map {
        MapId::Farm => (40, 25),
        m => static_map(m).props.first().map_or((8, 8), |_| {
            let m = static_map(m);
            let (cx, cy) = (m.w / 2, m.h / 2);
            (0..m.w * m.h)
                .map(|i| (i % m.w, i / m.w))
                .filter(|p| !m.is_solid(p.0, p.1))
                .min_by_key(|p| (p.0 - cx).abs() + (p.1 - cy).abs())
                .unwrap_or((8, 8))
        }),
    };
    w.p.map = map;
    (w.p.x, w.p.y) = (x as f32 * TILE + 8.0, y as f32 * TILE + 13.0);
    match id {
        "isolde" => w.enter_floor(100),
        "unsaid_end" => w.go_under(),
        _ => {}
    }
    if let Some(m) = &mut w.mine {
        m.mons.clear()
    }
    if id == "isolde" {
        (w.p.x, w.p.y) = (13.0 * TILE + 8.0, 12.0 * TILE + 13.0)
    }
    w.place_npcs_for_day();
    w.schedule_npcs();
    w.ev.clear();
    w.freeze_time = true;
    w.start_event(id);
    w
}
