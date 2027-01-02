//! Every place and every screen, staged. Used for golden images and for the README.
use crate::*;
use game::title::Page;
use MapId::*;

/// A name, and what sets it up.
pub type Scene = (&'static str, fn() -> Rig);
fn fest(r: Rig) -> Rig {
    done(r.with(|w| w.pass_time(10.0)))
}
/// The museum, seen from here, with everything in it but one thing in so many. 0: nothing missing; 99: nothing there.
fn hall(x: i32, y: i32, gap: usize) -> Rig {
    done(Rig::world(0, 9, 11.0).at(Museum, x, y, Dir::Up).with(|w| {
        let all = sim::museum::SETS.iter().flat_map(|s| &s.items);
        w.museum.extend(all.enumerate().filter(|(i, _)| gap == 0 || gap < 99 && i % gap > 0).map(|i| i.1.key().to_string()))
    }))
}
/// Standing about with a net, and these sitting round you.
fn insects(season: u32, day: u32, hour: f32, m: MapId, (x, y): (i32, i32), who: &[&str]) -> Rig {
    let mut r = Rig::world(season, day, hour).at(m, x, y, Dir::Down);
    r.settle();
    r.g.w.p.inv[0] = Some(Stack::new(it("net"), 1));
    r.g.w.p.sel = 0;
    r.g.w.swarm = Default::default();
    for (i, id) in who.iter().enumerate() {
        let a = i as f32 * 1.1 + 0.3;
        r.g.w.set_bug(id, x as f32 * 16.0 + 8.0 + a.cos() * 52.0, y as f32 * 16.0 + 8.0 + a.sin() * 34.0)
    }
    r.run(20);
    r
}
/// A garden with one of everything, hedged in on three sides.
fn garden(w: &mut World) {
    for (x, y) in (34..62).flat_map(|x| (17..36).map(move |y| (x, y))) {
        w.remove(Farm, x, y);
        w.soil.remove(&(x, y));
    }
    let mut put = |x: i32, y: i32, k: &str| w.put(Farm, x, y, Obj::Deco(it(k)));
    for x in 39..=55 {
        put(x, 20, "box_hedge");
        if x != 47 {
            put(x, 30, "white_fence")
        }
    }
    for y in 21..=25 {
        put(39, y, "box_hedge");
        put(55, y, "box_hedge")
    }
    for y in 26..30 {
        put(39, y, "white_fence");
        put(55, y, "white_fence")
    }
    for y in 24..=33 {
        put(47, y, if y == 30 { "rose_arch" } else { "brick_path" })
    }
    for x in (41..=46).chain(48..=53) {
        put(x, 25, "stepping_path")
    }
    for (x, y, k) in [
        (47, 23, "garden_fountain"),
        (44, 22, "topiary_tree"),
        (50, 22, "topiary_tree"),
        (45, 28, "garden_lantern"),
        (49, 28, "garden_lantern"),
        (41, 23, "bird_bath"),
        (53, 23, "garden_sundial"),
        (42, 28, "flower_trough"),
        (43, 28, "flower_trough"),
        (51, 28, "flower_trough"),
        (52, 28, "flower_trough"),
        (41, 27, "garden_gnome"),
        (53, 26, "pinwheel"),
    ] {
        put(x, y, k)
    }
}

/// The inn, once everybody has had time to walk there.
fn evening(day: u32, hour: f32, x: i32, y: i32) -> Rig {
    let mut r = Rig::world(0, day, hour).at(Inn, x, y, Dir::Up).with(|w| w.npcs.iter_mut().for_each(|n| n.met = true));
    r.run(20);
    r.g.w.min = hour * 60.0;
    done(r)
}

/// The controls page for a controller, with one of the layouts chosen.
fn laid_out(d: Device, layout: u8) -> Rig {
    let mut r = Rig::world(1, 9, 11.0).at(Farm, 47, 23, Dir::Down).with(lived_in).device(d);
    r.g.settings.layout = layout;
    r.settle();
    r.open(Menu::Controls);
    r
}

fn done(mut r: Rig) -> Rig {
    r.settle();
    r
}
/// Everything you can put up yourself, standing round one yard. `left`: days until Bram is done.
fn built_up(w: &mut World, left: u32) {
    use sim::farm::Plot;
    for (k, at) in [("greenhouse", (47, 30)), ("storehouse", (57, 31)), ("workshed", (66, 31)), ("fishpond", (49, 38))] {
        let fish = (k == "fishpond").then(|| it("carp"));
        w.plots.insert(k.into(), Plot { at: Some(at), ready: w.day + left, old: left == 0, fish, n: 6, ..Default::default() });
    }
    if let Some(o) = w.objs.get_mut(&Farm) {
        o.retain(|t, _| !(44..75).contains(&t.0) || !(28..45).contains(&t.1))
    }
    w.clear_plots();
    for x in [4, 6, 11, 13] {
        w.put(Storehouse, x, 2, Obj::Chest(vec![Some(Stack::new(it("wood"), 99)); 36]))
    }
}
/// Married to this neighbour, on this day.
fn wed(id: &str, season: u32, day: u32, hour: f32) -> Rig {
    Rig::world(season, day, hour).with(move |w| {
        w.p.house = 2;
        w.refit();
        w.npcs[sim::data::npc_ix(id).unwrap()].points = 1755;
        w.stats.insert("fiance".into(), sim::data::npc_ix(id).unwrap() as u32 + 1);
        w.start_event("wedding");
        while w.scene.is_some() {
            w.tick(0.1, &sim::Control::default());
            if w.scene.as_ref().is_some_and(|s| s.line.is_some()) {
                w.scene_advance(0)
            }
        }
        w.min = hour * 60.0;
        w.day = (season * 28 + day) - 1;
        w.ev.clear();
        w.place_npcs_for_day();
        w.schedule_npcs()
    })
}
/// An evening out with this neighbour, as far as its nth line.
fn out_with(id: &'static str, place: u32, line: usize) -> Rig {
    let mut r = Rig::world(1, 9, 19.0).with(move |w| {
        let i = sim::data::npc_ix(id).unwrap();
        w.npcs[i].dating = true;
        w.npcs[i].points = 1000;
        for (k, v) in [("date_day", w.day + 1), ("date_who", i as u32), ("date_place", place)] {
            w.stats.insert(k.into(), v);
        }
        let (m, x, y) = sim::map::resolve_spot(sim::courting::PLACES[place as usize].spot).unwrap();
        w.p.map = m;
        (w.p.x, w.p.y) = (x as f32 * 16.0 + 8.0, y as f32 * 16.0 + 13.0);
        let n = &mut w.npcs[i];
        (n.map, n.x, n.y) = (m, w.p.x + 16.0, w.p.y);
        n.path.clear();
    });
    lines(&mut r, line);
    r
}
/// Let a scene run up to its nth line.
fn lines(r: &mut Rig, n: usize) {
    for k in 0..=n {
        for _ in 0..3000 {
            if r.g.w.scene.as_ref().is_some_and(|s| s.line.is_some()) {
                break;
            }
            r.run(1)
        }
        if k < n {
            r.g.w.scene_advance(0);
            r.g.talk = None;
            r.run(1)
        }
    }
    r.run(90)
}
fn wedding(id: &'static str, n: usize) -> Rig {
    let mut r = Rig::world(0, 12, 11.0).with(move |w| {
        w.p.house = 2;
        w.refit();
        w.stats.insert("fiance".into(), sim::data::npc_ix(id).unwrap() as u32 + 1);
        w.start_event("wedding")
    });
    lines(&mut r, n);
    r
}
/// With a plan in hand, looking for somewhere to put it.
fn choosing(x: i32, y: i32) -> Rig {
    let mut r = Rig::world(0, 9, 11.0).at(Farm, x, y, Dir::Up).with(|w| {
        built_up(w, 0);
        w.plots.get_mut("greenhouse").unwrap().at = None;
        w.p.inv[0] = Some(Stack::new(it("plan_greenhouse"), 1));
        w.p.sel = 0
    });
    r.settle();
    r.run(20);
    r
}
/// The fen, once the hurdle has been untied.
fn fen(season: u32, hour: f32) -> Rig {
    let mut r = Rig::world(season, 9, hour);
    r.g.w.flags.insert("fen_open".into());
    r
}
/// The second summer, with the thorns out of the way.
fn hush() -> Rig {
    let mut r = Rig::world(1, 14, 11.0);
    r.g.w.day += 112;
    r.g.w.flags.insert("hush_open".into());
    r
}
/// Torsten is about, and his business has got as far as this.
fn hunted(leg: u32) -> Rig {
    let mut r = hush();
    let w = &mut r.g.w;
    w.flags.extend(["hush_done", "hunter_here"].map(String::from));
    w.errands.insert("hunter".into(), (leg, 0));
    r
}
/// Torsten living at the inn.
fn lodging(hour: f32) -> Rig {
    let mut r = Rig::world(2, 10, hour);
    let w = &mut r.g.w;
    w.flags.extend(["hunter_stays", "unsaid_done", "silver_given"].map(String::from));
    w.stats.insert("hunter_stay_day".into(), w.day);
    w.stats.insert("hunter_stay_year".into(), w.year());
    r
}
fn hot(mut r: Rig) -> Rig {
    r.g.w.weather = Weather::Heat;
    done(r)
}
fn friends(w: &mut World) {
    for i in 0..w.npcs.len() {
        w.npcs[i].met = true;
        w.stats.insert(format!("tale_{i}"), 2);
    }
}
fn menu(m: Menu) -> Rig {
    let mut r = Rig::world(1, 9, 11.0).at(Farm, 40, 25, Dir::Right).with(lived_in);
    r.settle();
    r.open(m);
    r
}
/// The town as it is found: nothing mended yet.
fn ruins(w: &mut World) {
    w.works.clear();
    w.flags.retain(|f| !f.starts_with("built_"));
    w.place_npcs_for_day();
    w.ev.clear()
}
fn work(w: &mut World, id: &str, given: &[u32]) {
    w.works.insert(id.into(), sim::works::Work { given: given.to_vec(), ..Default::default() });
}
fn raise(w: &mut World, id: &str) {
    w.works.insert(id.into(), sim::works::Work { ready: Some(w.day + 3), ..Default::default() });
    w.place_npcs_for_day();
    w.ev.clear()
}
fn tab(t: Tab) -> Rig {
    menu(Menu::Bag(t))
}
fn ui(u: Ui) -> Rig {
    menu(Menu::Of(u))
}
fn title(p: Page) -> Rig {
    let mut r = Rig::new(1440, 810);
    r.settle();
    r.g.screen = Screen::Title(p);
    r.settle();
    r
}
fn create(page: usize) -> Rig {
    let mut r = title(Page::Main);
    r.g.title.begin();
    r.g.screen = Screen::Title(Page::Create);
    r.g.title.dressing.page = page;
    r.settle();
    r
}
/// Where most wild things can be seen at once, after so many steps.
fn wild(season: u32, hour: f32, map: sim::MapId, steps: usize) -> Rig {
    let mut r = Rig::world(season, 9, hour).at(map, 30, 24, Dir::Down);
    r.g.w.weather = sim::Weather::Sun;
    r.run(2);
    let all = r.g.view.fauna();
    let round = |x: i32, y: i32| all.iter().filter(|b| (b.1 - x).abs() < 200 && (b.2 - y).abs() < 110).count();
    let free = |r: &Rig, x: i32, y: i32| {
        !r.g.w.tile_blocked(map, x, y, false)
            && (map != Forest || y < 46)
            && all.iter().all(|b| (b.1 - x * 16).abs() > 70 || (b.2 - y * 16).abs() > 70)
    };
    let spots = (0..60).flat_map(|y| (0..90).map(move |x| (x, y))).filter(|&(x, y)| free(&r, x, y));
    if let Some((x, y)) = spots.max_by_key(|&(x, y)| round(x * 16, y * 16)) {
        (r.g.w.p.x, r.g.w.p.y) = (x as f32 * 16.0 + 8.0, y as f32 * 16.0 + 12.0);
    }
    r.g.view.reset();
    r.run(steps);
    r
}
/// The start of a new game, up to the line with these words in it.
fn opening(words: &str) -> Rig {
    let mut r = Rig::new(1440, 810);
    r.g.start(World::new(5, "Robin", "Wickfield", Avatar::default()), 0);
    for _ in 0..200 {
        for _ in 0..3000 {
            r.step();
            if r.g.talk.is_some() {
                break;
            }
        }
        if r.g.talk.as_ref().is_none_or(|t| t.text.contains(words)) {
            break;
        }
        r.g.w.scene_advance(0);
        r.g.talk = None
    }
    r.run(400);
    r
}
/// A floor of the mine, with you standing near something that lives there.
fn floor(n: u32) -> Rig {
    let mut r = Rig::world(1, 9, 13.0).with(lived_in).with(|w| {
        w.p.sel = 5;
        w.enter_floor(n)
    });
    // stand near a monster if there is one, so the picture has some life in it
    if let Some((x, y)) = r.g.w.mine.as_ref().and_then(|m| m.mons.first().map(|m| (m.x, m.y))) {
        let me = (r.g.w.p.x, r.g.w.p.y);
        let l = ((x - me.0).powi(2) + (y - me.1).powi(2)).sqrt();
        let mut k = 0.0;
        while k < l {
            let t = 1.0 - k / l;
            let p = (me.0 + (x - me.0) * t, me.1 + (y - me.1) * t);
            if k > 46.0 && !r.g.w.box_blocked(Mine, p.0, p.1, false) {
                r.g.w.p.x = p.0;
                r.g.w.p.y = p.1;
                break;
            }
            k += 4.0
        }
    }
    r.g.toasts.clear();
    r.g.w.p.hurt = 0.4;
    r.run(45);
    r
}

/// A floor below `from` with a bridge over that, seen from beside the bridge.
fn bridge(from: u32, over: G) -> Rig {
    let mut r = Rig::world(1, 9, 13.0).with(lived_in);
    for (day, n) in (9..40).flat_map(|d| (from..from + 18).map(move |n| (d, n))).filter(|n| n.1 % 5 != 0) {
        r.g.w.day = day;
        r.g.w.enter_floor(n);
        let m = r.g.w.mine.as_ref().unwrap();
        let tiles = (2..m.map.w - 2).flat_map(|x| (3..m.map.h - 3).map(move |y| (x, y)));
        let by = |x: i32, y: i32| {
            let g = |a: i32, b: i32| m.map.at(x + a, y + b);
            let side = g(1, 0) == G::Plank && g(2, 0) == G::Plank && (g(1, 2) == over || g(2, 2) == over);
            let down = g(0, 1) == G::Plank && g(0, 2) == G::Plank && (g(2, 1) == over || g(2, 2) == over);
            g(0, 0) == G::CaveFloor && (side || down)
        };
        let found = tiles.into_iter().find(|(x, y)| by(*x, *y) && r.g.w.obj(Mine, *x, *y).is_none());
        if let Some((x, y)) = found {
            (r.g.w.p.x, r.g.w.p.y, r.g.w.p.dir) = (x as f32 * 16.0 + 8.0, y as f32 * 16.0 + 11.0, Dir::Right);
            break;
        }
    }
    r.g.toasts.clear();
    r.g.w.p.hurt = 0.4;
    r.run(45);
    r
}

/// Every picture that `shots` and `golden` can take.
pub const SCENES: &[Scene] = &[
    ("title", || title(Page::Main)),
    ("title_update", || {
        let mut r = title(Page::Main);
        r.g.updates.state = game::Update::Offered("0.3.0".into());
        r.settle();
        r
    }),
    ("title_create", || create(0)),
    ("title_create_head", || create(1)),
    ("title_create_clothes", || create(2)),
    ("ui_wardrobe", || {
        let mut r = Rig::world(1, 9, 13.0).with(lived_in).with(|w| {
            let a = &mut w.p.avatar;
            (a.gender, a.age, a.build, a.hair, a.beard, a.top, a.hat) = (1, 4, 4, 0, 3, 9, 2);
            w.p.map = FarmHouse
        });
        r.settle();
        r.open(Menu::Of(Ui::Wardrobe));
        r
    }),
    ("title_load", || title(Page::Load)),
    ("controls_keys", || menu(Menu::Controls)),
    ("controls_trackpad", || {
        let mut r = Rig::world(1, 9, 11.0).at(Farm, 47, 23, Dir::Down).with(lived_in).device(Device::Touchpad);
        r.settle();
        r.open(Menu::Controls);
        r
    }),
    ("controls_xbox", || {
        let mut r = Rig::world(1, 9, 11.0).at(Farm, 47, 23, Dir::Down).with(lived_in).device(Device::Xbox);
        r.settle();
        r.open(Menu::Controls);
        r
    }),
    ("controls_playstation", || {
        let mut r = Rig::world(1, 9, 11.0).at(Farm, 47, 23, Dir::Down).with(lived_in).device(Device::PlayStation);
        r.settle();
        r.open(Menu::Controls);
        r
    }),
    ("controls_valley", || laid_out(Device::Nintendo, 1)),
    ("controls_triggers", || laid_out(Device::Xbox, 2)),
    ("controls_lefthanded", || laid_out(Device::PlayStation, 3)),
    ("valley_pointer", || {
        let mut r = Rig::world(1, 9, 11.0).at(Farm, 47, 23, Dir::Down).with(lived_in).device(Device::Nintendo);
        r.g.settings.layout = 1;
        r.settle();
        r.i.point = (0.8, 0.5);
        r.run(12);
        r.i.point = (0.0, 0.0);
        r.run(3);
        r
    }),
    ("deck_controls", || {
        let mut r = Rig::world(1, 9, 11.0).at(Farm, 47, 23, Dir::Down).with(lived_in).device(Device::Deck);
        r.i.screen = (1280, 800);
        r.settle();
        r.open(Menu::Controls);
        r
    }),
    ("old_crops", || {
        let mut r = Rig::world(1, 20, 11.0).at(Farm, 47, 27, Dir::Up).with(lived_in);
        let kinds = ["cindercorn", "lampbean", "firstberry", "kingroot", "saltmelon"];
        for (x, y) in (42..52).flat_map(|x| (22..27).map(move |y| (x, y))) {
            let item = it(kinds[y as usize - 22]);
            let n = DATA.crops.iter().find(|c| c.item == item).unwrap().stages.len() as u8;
            let stage = if x > 44 { n } else { x as u8 - 41 };
            let crop = Some(Crop { item, stage, day: 0, regrowing: false, dead: false });
            r.g.w.remove(Farm, x, y);
            r.g.w.soil.insert((x, y), Soil { water: true, crop, ..Default::default() });
        }
        r.g.w.p.inv[10] = Some(Stack::new(it("ancient_seed"), 1));
        r.g.w.p.sel = 10;
        r.settle();
        r
    }),
    ("farm_ruins", || {
        let mut r = Rig::world(0, 2, 10.0).at(Farm, 62, 20, Dir::Up).with(ruins);
        r.settle();
        r
    }),
    ("shade_morning", || done(Rig::world(0, 9, 7.2).at(Town, 58, 44, Dir::Down))),
    ("dusk_summer", || done(Rig::world(1, 12, 18.8).at(Town, 58, 44, Dir::Down))),
    ("dusk_autumn", || done(Rig::world(2, 12, 18.8).at(Town, 58, 44, Dir::Down))),
    ("dusk_winter", || done(Rig::world(3, 12, 18.8).at(Town, 58, 44, Dir::Down))),
    ("dawn_winter", || done(Rig::world(3, 12, 7.0).at(Town, 58, 44, Dir::Down))),
    ("shade_noon", || done(Rig::world(0, 9, 13.0).at(Town, 58, 44, Dir::Down))),
    ("shade_evening", || done(Rig::world(0, 9, 17.6).at(Town, 58, 44, Dir::Down))),
    ("shade_farm", || done(Rig::world(2, 9, 16.5).at(Farm, 40, 24, Dir::Down))),
    ("farm_first_day", || {
        let mut r = Rig::world(0, 2, 10.0).at(Farm, 40, 21, Dir::Up).with(ruins);
        r.settle();
        r
    }),
    ("farm_ruin_house", || {
        let mut r = Rig::world(2, 2, 19.5).at(Farm, 40, 21, Dir::Up).with(ruins);
        r.settle();
        r
    }),
    ("farm_raising", || {
        let mut r = Rig::world(0, 9, 11.0).at(Farm, 62, 20, Dir::Up).with(ruins).with(|w| {
            w.coop = 1;
            w.build_queue = Some(("coop".into(), 30));
            raise(w, "barn")
        });
        r.settle();
        r
    }),
    ("ui_works_barn", || {
        let mut r = Rig::world(0, 9, 11.0).at(Farm, 66, 18, Dir::Up).with(ruins).with(|w| work(w, "barn", &[120, 100, 0, 800]));
        r.settle();
        r.open(Menu::Of(Ui::Works("barn".into())));
        r
    }),
    ("ui_build_ruins", || {
        let mut r = Rig::world(0, 9, 11.0).at(Farm, 66, 18, Dir::Up).with(ruins);
        r.settle();
        r.open(Menu::Of(Ui::Build));
        r
    }),
    ("ruin_tearoom", || {
        let mut r = Rig::world(0, 9, 11.0).at(Town, 50, 42, Dir::Up).with(ruins).with(|w| {
            w.works.insert("tearoom".into(), Default::default());
        });
        r.settle();
        r
    }),
    ("ruin_north", || {
        let mut r = Rig::world(0, 9, 11.0).at(Town, 70, 23, Dir::Up).with(ruins);
        r.settle();
        r
    }),
    ("ruin_south", || {
        let mut r = Rig::world(0, 9, 11.0).at(Town, 50, 75, Dir::Up).with(ruins).with(|w| {
            work(w, "netloft", &[60, 60, 4, 900]);
        });
        r.settle();
        r
    }),
    ("ruin_east", || {
        let mut r = Rig::world(0, 9, 11.0).at(Town, 88, 45, Dir::Up).with(ruins);
        r.settle();
        r
    }),
    ("ruin_tearoom_snow", || {
        let mut r = Rig::world(3, 9, 11.0).at(Town, 50, 42, Dir::Up).with(ruins).with(|w| {
            w.works.insert("tearoom".into(), Default::default());
        });
        r.settle();
        r
    }),
    ("ruin_tearoom_night", || {
        let mut r = Rig::world(0, 9, 21.0).at(Town, 50, 42, Dir::Up).with(ruins).with(|w| {
            w.works.insert("tearoom".into(), Default::default());
        });
        r.settle();
        r
    }),
    ("raise_tearoom", || {
        let mut r = Rig::world(0, 9, 11.0).at(Town, 50, 42, Dir::Up).with(ruins).with(|w| {
            raise(w, "tearoom");
        });
        r.settle();
        r
    }),
    ("raise_bakery", || {
        let mut r = Rig::world(0, 9, 11.0).at(Town, 78, 33, Dir::Up).with(ruins).with(|w| {
            raise(w, "bakery");
        });
        r.settle();
        r
    }),
    ("raise_bandstand", || {
        let mut r = Rig::world(0, 9, 11.0).at(Town, 55, 84, Dir::Up).with(ruins).with(|w| {
            raise(w, "bandstand");
        });
        r.settle();
        r
    }),
    ("raise_school", || {
        let mut r = Rig::world(0, 9, 11.0).at(Town, 64, 23, Dir::Up).with(ruins).with(|w| {
            raise(w, "school");
        });
        r.settle();
        r
    }),
    ("town_bakery", || done(Rig::world(0, 9, 11.0).at(Town, 78, 33, Dir::Up))),
    ("town_bandstand", || done(Rig::world(2, 7, 13.0).at(Town, 55, 84, Dir::Up))),
    ("bakery", || done(Rig::world(0, 9, 11.0).at(Bakery, 11, 14, Dir::Up))),
    ("ruin_night", || {
        let mut r = Rig::world(0, 9, 21.0).at(Town, 60, 47, Dir::Up).with(ruins);
        r.settle();
        r
    }),
    ("ui_works", || {
        let mut r = Rig::world(0, 9, 11.0).at(Town, 50, 72, Dir::Up).with(lived_in).with(ruins).with(|w| {
            work(w, "netloft", &[60, 60, 4, 900]);
        });
        r.settle();
        r.open(Menu::Of(Ui::Works("netloft".into())));
        r
    }),
    ("ui_works_raising", || {
        let mut r = Rig::world(0, 9, 11.0).at(Town, 50, 72, Dir::Up).with(lived_in).with(ruins).with(|w| raise(w, "bakery"));
        r.settle();
        r.open(Menu::Of(Ui::Works("bakery".into())));
        r
    }),
    ("map_ruins", || {
        let mut r = Rig::world(0, 9, 11.0).at(Town, 58, 47, Dir::Down).with(ruins).with(|w| work(w, "tearoom", &[10, 0, 0, 0]));
        r.settle();
        r.open(Menu::Bag(Tab::Map));
        r.run(2);
        r.point(988.0, 364.0);
        r
    }),
    ("title_options", || title(Page::Options)),
    ("title_updates", || {
        let mut r = title(Page::Updates(false));
        r.g.updates.able = true;
        r.g.updates.state = game::Update::Offered("0.3.0".into());
        r.g.updates.notes = game::update::changes("0.2.0").iter().rev().map(|s| s.to_string()).collect();
        r.settle();
        r
    }),
    ("updates_ready", || {
        let mut r = menu(Menu::Updates);
        r.g.updates.able = true;
        r.g.updates.state = game::Update::Ready("0.3.0".into());
        r.settle();
        r
    }),
    ("title_drill", || title(Page::Drill)),
    ("title_scenes", || title(Page::Scenes)),
    ("title_credits", || title(Page::Credits)),
    ("opening", || opening("find it a shelf")),
    ("opening_letter", || opening("your name")),
    ("opening_choice", || opening("What will you do")),
    ("opening_road", || opening("Two trains")),
    ("arrival", || opening("There you are")),
    ("farm_spring", || done(Rig::world(0, 9, 10.0).at(Farm, 44, 23, Dir::Down))),
    ("farm_soil", || {
        done(Rig::world(0, 9, 11.0).at(Farm, 50, 34, Dir::Down).with(|w| {
            w.objs.remove(&Farm);
            for (x, y) in (43..58).flat_map(|x| (30..40).map(move |y| (x, y))) {
                let (dx, dy) = (x - 46, y - 34);
                let plot = dx * dx + dy * dy < 9 || x > 51 && y > 31 && y < 37 || y == 34 || (x, y) == (50, 31);
                if plot {
                    w.soil.insert((x, y), sim::Soil { water: x > 53 || dx * dx + dy * dy < 4 || x == 49, ..Default::default() });
                }
            }
        }))
    }),
    ("farm_overgrown", || {
        done(Rig::world(0, 9, 11.0).at(Farm, 50, 36, Dir::Up).with(|w| {
            w.objs.remove(&Farm);
            for (x, y) in (43..58).flat_map(|x| (29..35).map(move |y| (x, y))) {
                let wild = ((x - 43) / 4 + (x * 7 + y * 5) % 2).min(3) as u8;
                w.soil.insert((x, y), sim::Soil { wild, ..Default::default() });
            }
        }))
    }),
    ("hover", || {
        let mut r = Rig::world(1, 9, 11.0).at(Farm, 47, 23, Dir::Down).with(lived_in);
        r.run(60);
        r.aim(50, 26);
        r.run(3);
        r
    }),
    ("farm_summer", || done(Rig::world(1, 9, 11.0).at(Farm, 47, 23, Dir::Down).with(lived_in))),
    ("wild_forest", || wild(0, 10.0, Forest, 30)),
    ("wild_farm", || wild(2, 11.0, Farm, 900)),
    ("wild_beach", || wild(1, 11.0, Beach, 900)),
    ("wild_dusk", || wild(1, 20.5, Forest, 900)),
    ("farm_fall", || done(Rig::world(2, 17, 16.0).at(Farm, 47, 23, Dir::Down).with(lived_in))),
    ("farm_winter", || done(Rig::world(3, 6, 12.0).at(Farm, 47, 23, Dir::Down).with(lived_in))),
    ("town_spring", || done(Rig::world(0, 9, 11.0).at(Town, 40, 34, Dir::Down))),
    ("forest_fall", || done(Rig::world(2, 9, 14.0).at(Forest, 34, 26, Dir::Down))),
    ("winter_sun", || done(Rig::world(3, 9, 11.0).at(Farm, 47, 23, Dir::Down).with(|w| w.weather = sim::Weather::Sun))),
    ("square_edge", || done(Rig::world(1, 9, 11.0).at(Town, 51, 52, Dir::Down))),
    ("square_edge_snow", || done(Rig::world(3, 9, 11.0).at(Town, 51, 52, Dir::Down))),
    ("sample_spring", || done(Rig::world(0, 9, 11.0).at(Farm, 50, 27, Dir::Down).with(sample_farm))),
    ("sprinklers", || {
        let mut r = Rig::world(1, 9, 6.6).at(Farm, 40, 26, Dir::Up).with(|w| {
            for x in 26..56 {
                for y in 16..34 {
                    w.remove(Farm, x, y);
                    w.soil.insert((x, y), Default::default());
                }
            }
            for (k, x, y) in [
                ("sprinkler", 32, 20),
                ("sprinkler2", 37, 20),
                ("sprinkler_row", 42, 20),
                ("sprinkler_spin", 47, 20),
                ("sprinkler_feed", 33, 28),
                ("sprinkler3", 38, 28),
                ("sprinkler_tower", 47, 28),
            ] {
                w.put(Farm, x, y, Obj::Machine { id: it(k), input: None, out: None, left: 0.0 })
            }
        });
        r.settle();
        r
    }),
    ("sample_summer", || done(Rig::world(1, 9, 11.0).at(Farm, 50, 27, Dir::Down).with(sample_farm))),
    ("sample_fall", || done(Rig::world(2, 9, 11.0).at(Farm, 50, 27, Dir::Down).with(sample_farm))),
    ("sample_winter", || done(Rig::world(3, 9, 11.0).at(Farm, 50, 27, Dir::Down).with(sample_farm))),
    ("farm_orchard", || done(Rig::world(2, 9, 10.0).at(Farm, 29, 32, Dir::Down).with(sample_farm))),
    // animals low in a tile of crops or long grass: the leaves close in front of them
    ("farm_among", || {
        done(Rig::world(1, 9, 11.0).at(Farm, 58, 17, Dir::Down).with(lived_in).with(|w| {
            let mut spots: Vec<_> = w.soil.iter().filter(|s| s.1.crop.is_some()).map(|s| *s.0).collect();
            spots.sort_unstable();
            let (n, len) = (w.animals.len(), spots.len());
            for (i, a) in w.animals.iter_mut().enumerate() {
                let (x, y) = if i % 3 == 2 { (56 + i as i32 * 2, 14) } else { spots[i * len / n] };
                (a.map, a.x, a.y) = (Some(Farm), x as f32 * 16.0 + 8.0, y as f32 * 16.0 + 15.0);
                if i % 3 == 2 {
                    w.objs.entry(Farm).or_default().insert((x, y), Obj::Grass(i as u8 % 4));
                }
            }
            let (x, y) = spots[len / 2];
            (w.p.x, w.p.y) = (x as f32 * 16.0, y as f32 * 16.0 + 60.0)
        }))
    }),
    ("farm_paths", || {
        done(Rig::world(0, 9, 11.0).at(Farm, 52, 24, Dir::Down).with(sample_farm).with(|w| {
            // part of the old lane has been taken up, and wild things grow about
            for x in 46..56 {
                w.lifted.insert((x, 27));
                w.lifted.insert((x, 28));
            }
            for (i, k) in sim::farm::FORAGE[0].iter().enumerate() {
                w.objs.entry(Farm).or_default().insert((46 + i as i32 * 2, 27), Obj::Forage(it(k)));
            }
        }))
    }),
    ("farm_pasture", || done(Rig::world(1, 9, 11.0).at(Farm, 58, 17, Dir::Down).with(lived_in))),
    // every way a fence can turn, and one post on its own
    ("farm_fences", || {
        done(Rig::world(0, 9, 11.0).at(Farm, 47, 26, Dir::Down).with(|w| {
            let o = w.objs.entry(Farm).or_default();
            for y in 20..=32 {
                for x in 38..=58 {
                    o.remove(&(x, y));
                    let wall = (40..=54).contains(&x)
                        && (22..=30).contains(&y)
                        && (x == 40 || x == 46 || x == 54 || y == 22 || y == 26 || y == 30);
                    if wall && !(48..=50).contains(&x) || (x, y) == (56, 24) {
                        o.insert((x, y), Obj::Deco(it("fence")));
                    }
                }
            }
        }))
    }),
    ("pasture_corner", || done(Rig::world(0, 9, 11.0).at(Town, 10, 63, Dir::Down))),
    ("pasture_gate", || done(Rig::world(0, 9, 11.0).at(Town, 17, 70, Dir::Down))),
    ("farmhouse_shabby", || {
        let mut r = Rig::world(0, 2, 7.0).at(FarmHouse, 7, 5, Dir::Right).with(ruins);
        r.settle();
        r
    }),
    ("farmhouse_mending", || {
        let mut r = Rig::world(0, 9, 9.0).at(FarmHouse, 7, 5, Dir::Right).with(|w| {
            for k in ["floor", "windows", "hearth"] {
                w.flags.remove(&format!("built_{k}"));
                raise(w, k)
            }
        });
        r.settle();
        r
    }),
    ("farmhouse", || done(Rig::world(0, 9, 7.0).at(FarmHouse, 5, 6, Dir::Down))),
    // every room of the finest house done in a set of its own
    ("home_grand", || {
        let mut r = Rig::world(0, 9, 11.0).at(FarmHouse, 30, 6, Dir::Down).with(suited_home);
        r.settle();
        r
    }),
    ("home_bedroom", || {
        let mut r = Rig::world(0, 9, 20.5).at(FarmHouse, 20, 6, Dir::Down).with(suited_home);
        r.settle();
        r
    }),
    ("home_long", || {
        let mut r = Rig::world(0, 9, 19.0).at(FarmHouse, 27, 15, Dir::Down).with(suited_home);
        r.settle();
        r
    }),
    // a chair in hand, where it can go and where it can't
    ("arrange_hold", || arranging(3, 5, 6, 6)),
    ("arrange_deny", || arranging(3, 5, 10, 5)),
    ("arrange_look", || {
        let mut r = Rig::world(0, 9, 11.0).at(FarmHouse, 17, 5, Dir::Down);
        r.settle();
        r.open(Menu::Of(Ui::Arrange));
        r.tap(Act::Up);
        r.tap(Act::Up);
        r.run(20);
        r
    }),
    ("arrange_cupboard", || cupboard(0)),
    ("arrange_walls", || cupboard(1)),
    ("arrange_floors", || cupboard(2)),
    ("arrange_kitchen", || cupboard(3)),
    ("farm_repainted_snow", || {
        done(Rig::world(3, 9, 11.0).at(Farm, 40, 20, Dir::Up).with(|w| {
            w.home.outside = [2, 2, 2];
            w.p.house = 2;
            w.dig_cellar()
        }))
    }),
    ("farm_repainted", || {
        done(Rig::world(0, 9, 11.0).at(Farm, 40, 24, Dir::Up).with(|w| {
            w.home.outside = [4, 2, 3];
            w.p.house = 2
        }))
    }),
    ("cellar", || {
        done(Rig::world(0, 9, 11.0).at(Cellar, 8, 4, Dir::Up).with(|w| {
            w.dig_cellar();
            let wine = |q| Stack { id: it("wine"), n: 6, q, of: Some(it("grape")) };
            for (x, y, o) in [(9, 2, None), (10, 2, Some(1)), (13, 2, Some(3))] {
                let left = if o == Some(3) { 0.0 } else { 9000.0 };
                w.put(Cellar, x, y, Obj::Machine { id: it("cask"), input: Some(wine(0)), out: o.map(wine), left })
            }
            for x in 5..8 {
                w.put(Cellar, x, 6, Obj::Machine { id: it("keg"), input: Some(wine(0)), out: Some(wine(0)), left: 900.0 })
            }
        }))
    }),
    ("plots", || done(Rig::world(0, 9, 11.0).at(Farm, 57, 37, Dir::Down).with(|w| built_up(w, 0)))),
    ("plots_autumn", || done(Rig::world(2, 9, 18.8).at(Farm, 57, 37, Dir::Down).with(|w| built_up(w, 0)))),
    ("plots_snow", || done(Rig::world(3, 9, 11.0).at(Farm, 57, 37, Dir::Down).with(|w| built_up(w, 0)))),
    ("plots_raising", || done(Rig::world(1, 9, 11.0).at(Farm, 57, 37, Dir::Down).with(|w| built_up(w, 2)))),
    ("plots_choosing", || choosing(52, 37)),
    ("plots_refused", || choosing(45, 31)),
    ("bram_plots", || {
        let mut r = Rig::world(0, 9, 11.0).at(Carpenter, 6, 6, Dir::Up).with(|w| {
            w.p.gold = 20000;
            w.add_renown(1400);
            built_up(w, 0);
            w.plots.remove("greenhouse");
            w.plots.get_mut("workshed").unwrap().ready = w.day + 1;
            w.plots.get_mut("fishpond").unwrap().at = None
        });
        r.open(Menu::Of(Ui::Build));
        r.g.mem.sub = 4;
        r.run(20);
        r
    }),
    ("date_pier", || out_with("maren", 0, 1)),
    ("date_clearing", || out_with("rowan", 1, 1)),
    ("date_ridge", || out_with("sable", 2, 2)),
    ("date_tea", || out_with("toby", 3, 1)),
    ("date_porch", || out_with("emeric", 4, 5)),
    ("wedding_eve", || wedding("juniper", 1)),
    ("wedding", || wedding("juniper", 3)),
    ("wedding_kiss", || wedding("caspian", 9)),
    ("wedding_feast", || wedding("toby", 11)),
    ("married_home", || done(wed("juniper", 0, 13, 19.5).at(FarmHouse, 9, 7, Dir::Down))),
    ("married_night", || done(wed("maren", 0, 13, 23.0).at(FarmHouse, 9, 7, Dir::Down))),
    ("married_farm", || done(wed("linnea", 1, 13, 11.0).at(Farm, 41, 23, Dir::Up))),
    ("anniversary", || {
        let mut r = wed("linnea", 0, 13, 17.9).at(FarmHouse, 9, 7, Dir::Down);
        r.g.w.stats.insert("wed_on".into(), r.g.w.day + 1);
        r.g.w.day += 112;
        r.g.w.min = 1085.0;
        lines(&mut r, 1);
        r
    }),
    ("greenhouse", || {
        done(Rig::world(3, 9, 11.0).at(Greenhouse, 13, 12, Dir::Down).with(|w| {
            built_up(w, 0);
            w.mind_beds();
            for (i, (x, y)) in (4..28).flat_map(|x| (6..16).map(move |y| (x, y))).enumerate() {
                if w.map(Greenhouse).at(x, y) != G::Dirt || x == 27 {
                    continue;
                }
                let item = sim::data::DATA.crops[(y as usize * 2 + (x > 15) as usize) % 24].item;
                let crop =
                    (i % 11 != 3).then_some(Crop { item, stage: 2 + (i % 4) as u8, day: 0, regrowing: false, dead: false });
                w.soil.insert((x, y), Soil { water: i % 3 > 0, crop, ..Default::default() });
            }
        }))
    }),
    ("storehouse", || done(Rig::world(0, 9, 11.0).at(Storehouse, 8, 5, Dir::Up).with(|w| built_up(w, 0)))),
    ("workshed", || {
        done(Rig::world(0, 9, 11.0).at(Workshed, 7, 5, Dir::Up).with(|w| {
            built_up(w, 0);
            for (x, k) in [(2, "furnace"), (4, "keg"), (6, "loom"), (10, "cheese_press"), (12, "mill")] {
                if let Some(id) = sim::data::find(k) {
                    w.put(Workshed, x, 3, Obj::Machine { id, input: None, out: None, left: 0.0 })
                }
            }
        }))
    }),
    ("farm_hatch", || done(Rig::world(0, 9, 11.0).at(Farm, 35, 19, Dir::Up).with(|w| w.dig_cellar()))),
    ("farm_digging", || {
        done(Rig::world(0, 9, 11.0).at(Farm, 35, 20, Dir::Up).with(|w| w.build_queue = Some(("cellar".into(), w.day + 2))))
    }),
    ("coop", || done(Rig::world(3, 9, 9.0).at(Coop, 6, 7, Dir::Up).with(lived_in).with(|w| w.place_animals()))),
    ("barn", || done(Rig::world(3, 9, 9.0).at(Barn, 7, 7, Dir::Up).with(lived_in).with(|w| w.place_animals()))),
    ("town_square", || done(Rig::world(0, 6, 11.0).at(Town, 58, 53, Dir::Up))),
    ("town_square_south", || done(Rig::world(1, 9, 11.0).at(Town, 58, 55, Dir::Down))),
    ("town_terrace", || done(Rig::world(0, 9, 11.0).at(Town, 47, 42, Dir::Up))),
    ("town_terrace_dusk", || done(Rig::world(2, 9, 19.0).at(Town, 50, 43, Dir::Up))),
    ("town_lawn", || done(Rig::world(1, 9, 11.0).at(Town, 77, 40, Dir::Up))),
    ("town_bowls", || done(Rig::world(1, 9, 11.0).at(Town, 84, 71, Dir::Up))),
    ("town_herbs", || done(Rig::world(1, 9, 16.5).at(Town, 65, 73, Dir::Up))),
    ("town_garden", || done(Rig::world(1, 9, 11.0).at(Town, 78, 55, Dir::Down))),
    ("town_playground", || done(Rig::world(0, 9, 11.0).at(Town, 47, 52, Dir::Left))),
    ("town_lantern", || {
        done(Rig::world(1, 9, 20.4).at(Town, 102, 71, Dir::Left).with(|w| {
            w.flags.insert("lantern_lit".into());
        }))
    }),
    ("town_quay", || done(Rig::world(1, 9, 13.5).at(Town, 90, 43, Dir::Right))),
    ("town_headland", || done(Rig::world(0, 9, 10.0).at(Town, 107, 81, Dir::Up))),
    ("town_lane", || done(Rig::world(2, 9, 12.0).at(Town, 72, 22, Dir::Down))),
    ("town_south", || done(Rig::world(1, 9, 15.0).at(Town, 58, 74, Dir::Down))),
    ("town_shore", || done(Rig::world(1, 9, 11.0).at(Town, 97, 18, Dir::Down))),
    ("tearoom", || done(Rig::world(2, 9, 14.0).at(Tearoom, 8, 18, Dir::Up))),
    ("school_five", || {
        let mut r = reedmere(12, 1, (40, 20), 10.5);
        r.g.w.flags.insert("reed_pupils".into());
        r.g.w.place_npcs_for_day();
        done(r.at(School, 9, 12, Dir::Up))
    }),
    ("lesson", || {
        let mut r = reedmere(12, 1, (40, 20), 10.5);
        r.g.w.flags.insert("reed_pupils".into());
        r.g.w.stats.insert("lessons".into(), 1);
        r.g.w.place_npcs_for_day();
        let mut r = r.at(School, 14, 10, Dir::Up);
        r.run(60);
        r.g.w.interact((14, 9));
        reading(r, "None!")
    }),
    ("supper_bram", || supper("bram", "Good roof")),
    ("supper_sunniva", || supper("sunniva", "What colour")),
    ("supper_door", || supper("gus", "I BROUGHT")),
    ("gate_turn", || {
        let mut r = Rig::world(2, 9, 21.5);
        r.g.w.flags.insert("quiet_bell".into());
        r.g.w.stats.insert("gate_turns".into(), 6);
        let mut r = r.at(Mountain, 35, 11, Dir::Up);
        r.g.w.interact((35, 10));
        reading(r, "I saw there was")
    }),
    ("rounds", || {
        let mut r = Rig::world(1, 9, 17.3);
        r.g.w.flags.insert("rounds".into());
        let (x, y) = sim::lamps::ROUTE[14];
        let mut r = r.at(Town, x, y + 1, Dir::Up);
        r.run(30);
        r
    }),
    ("square_hole", || {
        let mut r = Rig::world(0, 9, 11.0);
        r.g.w.flags.insert("hole_dug".into());
        done(r.at(Town, 56, 55, Dir::Right))
    }),
    ("square_sign", || {
        let mut r = Rig::world(0, 9, 11.0);
        r.g.w.flags.extend(["hole_dug", "hole_sign"].map(String::from));
        done(r.at(Town, 56, 55, Dir::Right))
    }),
    ("school_singing", || {
        let mut r = reedmere(12, 1, (40, 20), 10.5);
        let w = &mut r.g.w;
        w.day += (9 - w.weekday() as u32) % 7;
        w.place_npcs_for_day();
        done(r.at(School, 8, 8, Dir::Up))
    }),
    ("school", || done(Rig::world(0, 9, 10.0).at(School, 7, 8, Dir::Up))),
    ("harbour", || done(Rig::world(0, 9, 10.0).at(Harbour, 12, 9, Dir::Left))),
    ("netloft", || done(Rig::world(0, 9, 19.0).at(NetLoft, 9, 7, Dir::Up))),
    ("gablehouse", || done(Rig::world(0, 9, 19.5).at(GableHouse, 6, 6, Dir::Up))),
    ("lamphouse", || done(Rig::world(0, 9, 20.5).at(LampHouse, 6, 6, Dir::Up))),
    ("town_market", || done(Rig::world(1, 6, 12.0).at(Town, 74, 50, Dir::Up))),
    ("town_river_dusk", || done(Rig::world(2, 9, 19.0).at(Town, 42, 47, Dir::Left))),
    ("town_night", || done(Rig::world(0, 9, 21.5).at(Town, 60, 46, Dir::Down))),
    ("town_rain", || {
        let mut r = Rig::world(0, 9, 14.0).at(Town, 58, 40, Dir::Down).with(|w| w.weather = Weather::Rain);
        r.run(120);
        r
    }),
    ("town_snow", || {
        let mut r = Rig::world(3, 9, 16.0).at(Town, 60, 46, Dir::Down);
        r.run(120);
        r
    }),
    ("town_ranch", || done(Rig::world(1, 9, 10.0).at(Town, 14, 60, Dir::Down))),
    ("forest", || done(Rig::world(1, 9, 9.0).at(Forest, 32, 18, Dir::Up))),
    ("forest_pond", || done(Rig::world(2, 9, 15.0).at(Forest, 18, 35, Dir::Down))),
    ("forest_hut", || done(Rig::world(0, 9, 19.5).at(Forest, 13, 30, Dir::Up))),
    ("beach_islet", || done(Rig::world(1, 9, 10.0).at(Beach, 17, 31, Dir::Left))),
    ("beach_sandbar", || done(Rig::world(1, 9, 10.0).at(Beach, 51, 31, Dir::Down))),
    ("forest_shrine", || done(Rig::world(0, 9, 11.0).at(Forest, 32, 15, Dir::Up))),
    ("forest_edge", || done(Rig::world(0, 9, 11.0).at(Forest, 30, 52, Dir::Down))),
    ("store_door", || done(Rig::world(0, 9, 11.0).at(Store, 8, 20, Dir::Down))),
    ("beach", || done(Rig::world(1, 9, 10.0).at(Beach, 33, 17, Dir::Down))),
    ("beach_pier", || done(Rig::world(1, 9, 19.0).at(Beach, 33, 31, Dir::Down))),
    ("mountain", || done(Rig::world(2, 9, 15.0).at(Mountain, 31, 14, Dir::Up))),
    ("hill_wild", || done(Rig::world(0, 9, 11.0).at(Hill, 29, 42, Dir::Up))),
    ("hill_lane", || done(hill(0, 7, 10.0).at(Hill, 30, 44, Dir::Up))),
    ("hill_summer", || done(hill(1, 11, 14.0).at(Hill, 29, 26, Dir::Up))),
    ("hill_fall", || done(hill(2, 11, 16.5).at(Hill, 29, 31, Dir::Up))),
    ("hill_top", || done(hill(2, 11, 17.5).at(Hill, 27, 8, Dir::Up))),
    ("hill_snow", || done(hill(3, 9, 11.0).at(Hill, 29, 38, Dir::Up))),
    ("hill_night", || done(hill(1, 11, 21.5).at(Hill, 20, 44, Dir::Up))),
    ("presshouse", || done(hill(2, 11, 11.0).at(PressHouse, 8, 9, Dir::Up))),
    ("ui_map_hill", || {
        let mut r = hill(0, 7, 10.0).at(Hill, 29, 42, Dir::Up);
        r.open(Menu::Bag(Tab::Map));
        r
    }),
    ("scene_late_bread", || upto("late_gertrude", 9.0, "They're all the same")),
    ("scene_late_light", || upto("late_first_light", 18.0, "Am I on it")),
    ("scene_late_dull", || upto("late_dull", 20.0, "And I was leanin")),
    ("scene_late_pell", || upto("late_umbrellas", 11.0, "Mrs PELL")),
    ("scene_late_brollies", || upto("late_umbrellas", 11.0, "I don't want one")),
    ("scene_late_bend", || upto("late_bend", 11.0, "It's iron")),
    ("scene_late_case", || upto("late_case", 11.0, "Oswin has gone")),
    ("air_rain", || feeling("bram", "sad+rain")),
    ("air_sun", || feeling("toby", "happy+sun")),
    ("air_stars", || feeling("sable", "surprised+stars")),
    ("air_notes", || feeling("caspian", "happy+notes")),
    ("air_dark", || feeling("vesper", "sad+dark")),
    ("air_steam", || feeling("mina", "surprised+steam")),
    ("wide_small", || {
        let mut r = Rig::world(1, 9, 11.0).at(Farm, 47, 23, Dir::Down).with(lived_in);
        (r.g.settings.zoom, r.g.settings.ui) = (2, -3);
        r.open(Menu::Bag(Tab::Items));
        wide(r)
    }),
    ("wide_large", || {
        let mut r = Rig::world(1, 9, 11.0).at(Town, 60, 50, Dir::Down);
        (r.g.settings.zoom, r.g.settings.ui) = (-2, 3);
        wide(r)
    }),
    ("wide_arrange_small", || {
        let mut r = arranging(3, 5, 6, 6);
        (r.g.settings.zoom, r.g.settings.ui) = (1, -2);
        wide(r)
    }),
    ("wide_title", || wide(title(Page::Main))),
    ("wide_town", || wide(Rig::world(2, 9, 11.0).at(Town, 60, 50, Dir::Down))),
    ("wide_bag", || wide(tab(Tab::Items))),
    ("wide_map", || wide(tab(Tab::Map))),
    ("wide_settings", || wide(tab(Tab::System))),
    ("wide_arrange", || wide(arranging(3, 5, 6, 6))),
    ("wide_umbrellas", || wide(upto("late_umbrellas", 11.0, "I don't want one"))),
    ("wide_inn", || wide(upto("late_dull", 20.0, "And I was leanin"))),
    ("wide_shop", || wide(upto("late_case", 11.0, "Oswin has gone"))),
    ("scene_hill_comes", || upto("hill_comes", 11.0, "You both look up")),
    ("scene_hill_meet", || upto("hill_comes", 11.0, "I'm Clemency")),
    ("scene_hill_goat", || upto("hill_goat", 11.0, "...She's eaten")),
    ("scene_hill_vine", || upto("hill_goat", 11.0, "It's ALIVE")),
    ("scene_hill_planted", || upto("hill_planted", 11.0, "Every fall until")),
    ("scene_hill_press", || upto("built_press", 18.0, "I haven't got a job")),
    ("scene_hill_cave", || upto("hill_cave", 11.0, "There's labels")),
    ("scene_hill_shared", || upto("hill_shared", 18.0, "It's very quiet")),
    ("scene_hill_frost", || upto("hill_frost", 21.0, "They've come up the lane")),
    ("scene_hill_dawn", || upto("hill_frost", 21.0, "There's four thousand")),
    ("scene_hill_picking", || upto("hill_picking", 14.0, "ME! Me, me")),
    ("scene_hill_vinegar", || upto("hill_vinegar", 17.0, "Everybody looks at Pim")),
    ("scene_hill_good", || upto("hill_good", 17.0, "Oh, there it is")),
    ("scene_hill_deed", || upto("hill_deed", 11.0, "Eleven. 'And are")),
    ("mountain_night", || {
        done(Rig::world(0, 9, 21.0).at(Mountain, 34, 14, Dir::Up).with(|w| _ = w.flags.insert("mine_open".into())))
    }),
    ("mountain_snow", || {
        done(Rig::world(3, 9, 11.0).at(Mountain, 36, 13, Dir::Up).with(|w| _ = w.flags.insert("mine_open".into())))
    }),
    ("varley_square", || upto("varley_comes", 11.0, "Conrad Varley")),
    ("varley_night", || upto("varley_night", 21.0, "There! Look")),
    ("varley_vote", || upto("varley_vote", 18.0, "Then ask")),
    ("varley_pegs", || {
        done(Rig::world(0, 20, 11.0).at(Town, 97, 80, Dir::Up).with(|w| {
            for f in ["varley_here", "varley_mast"] {
                w.flags.insert(f.into());
            }
        }))
    }),
    ("graveyard", || done(Rig::world(0, 9, 11.0).at(Town, 13, 20, Dir::Up))),
    ("teeth", || done(Rig::world(1, 9, 11.0).at(Cove, 26, 22, Dir::Up))),
    ("teeth_bay", || done(Rig::world(0, 9, 11.0).at(Cove, 24, 12, Dir::Up))),
    ("teeth_night", || done(Rig::world(2, 9, 21.0).at(Cove, 38, 16, Dir::Left))),
    ("aboard", || done(Rig::world(1, 9, 11.0).at(Wreck, 9, 8, Dir::Up))),
    ("lamplighter", || {
        // halfway round, at dusk, with the lamps behind him burning; then beside him, and on to the next lamp he climbs
        let mut r = Rig::world(2, 9, 18.6).at(Town, 54, 74, Dir::Up).with(lived_in);
        r.g.w.schedule_npcs();
        let silas = sim::data::npc_ix("silas").unwrap();
        let mut by = false;
        for _ in 0..6000 {
            r.step();
            if r.g.w.lamps.climb > 1.1 {
                let n = &r.g.w.npcs[silas];
                let (x, y) = n.tile();
                let free = sim::map::static_map(Town);
                if by {
                    break;
                }
                if let Some(d) = [3, -3, 2, -2].into_iter().find(|d| !free.is_solid(x + d, y + 1)) {
                    r = r.at(Town, x + d, y + 1, if d > 0 { Dir::Left } else { Dir::Right });
                    by = true
                }
            }
        }
        r
    }),
    ("vault_light", || upto("vault_light", 20.5, "They've put a name")),
    ("vault_will", || upto("vault_open", 11.0, "'I had a son")),
    ("vault_family", || upto("vault_family", 19.5, "I don't want it")),
    ("temple_found", || upto("temple_found", 11.0, "The old miners")),
    ("temple_bell", || upto("temple_bell", 19.5, "He puts the bell")),
    ("temple", || {
        let mut r = Rig::world(1, 9, 13.0).with(lived_in).with(|w| {
            w.flags.insert("temple_seen".into());
            w.enter_floor(w.temple_floor())
        });
        (r.g.w.p.x, r.g.w.p.y) = (15.5 * 16.0, 11.0 * 16.0);
        r.g.w.p.dir = Dir::Up;
        r.run(30);
        r
    }),
    ("vault", || done(Rig::world(1, 9, 11.0).at(Crypt, 9, 11, Dir::Up))),
    ("lodge", || done(Rig::world(0, 9, 11.0).at(Lodge, 5, 10, Dir::Up))),
    ("heat_farm", || hot(Rig::world(1, 9, 13.0).at(Farm, 40, 26, Dir::Down))),
    ("heat_town", || hot(Rig::world(1, 9, 12.0).at(Town, 57, 40, Dir::Down))),
    ("florist_outside", || done(Rig::world(1, 9, 11.0).at(Town, 69, 64, Dir::Up))),
    ("florist_outside_winter", || done(Rig::world(3, 9, 11.0).at(Town, 69, 64, Dir::Up))),
    ("florist", || done(Rig::world(0, 9, 11.0).at(Florist, 9, 19, Dir::Up))),
    ("camp", || done(Rig::world(4, 9, 7.5).at(Town, 45, 65, Dir::Up))),
    ("camp_night", || done(Rig::world(6, 9, 19.0).at(Town, 45, 65, Dir::Up))),
    ("camp_before", || done(Rig::world(0, 9, 11.0).at(Town, 45, 65, Dir::Up))),
    ("scene_wood", || upto("wood_quiet", 11.0, "This wood has talked")),
    ("scene_page", || upto("page_6", 20.0, "'And then I thought")),
    ("scene_pole", || upto("silas_rounds", 17.0, "That was Mr Penn's")),
    ("scene_pupils", || upto("reed_school", 9.0, "...That's GRANDAD")),
    ("scene_hole", || upto("hole_begins", 11.0, "It's beautifully done")),
    ("scene_hole_end", || upto("hole_ends", 11.0, "Then there's no hole")),
    ("scene_count", || upto("nettie_count", 20.5, "That one's mine")),
    ("scene_fifth", || upto("fifth_ship", 11.0, "She never would")),
    ("scene_thorns", || upto("hush_opens", 11.0, "'Bring them")),
    ("scene_hush", || upto("hush_found", 11.0, "There isn't a lock")),
    ("scene_hat", || upto("hush_hat", 15.0, "And there was this HAT")),
    ("scene_swords", || upto("hunter_comes", 11.0, "Torsten Vey.")),
    ("scene_camp", || upto("hunter_name", 17.0, "They look at each other")),
    ("scene_pot", || upto("hunter_brew", 20.0, "...That's better")),
    ("scene_stair", || upto("hunter_down", 20.5, "This is your last")),
    ("scene_silver", || upto("unsaid_end", 21.0, "It's my old one")),
    ("fight_silver", || fight::moment(92, "old_silver", true, 26, 6)),
    ("scene_heron", || upto("hunter_goes", 8.0, "No.")),
    ("scene_lodger", || upto("hunter_stays", 9.0, "With a pie")),
    ("scene_dumplings", || upto("hunter_talk1", 20.0, "The other tables")),
    ("scene_princess", || {
        duel(|s| {
            s.actors.iter().any(|a| a.id == "princess") && s.line.as_ref().is_some_and(|l| l.text.starts_with("I'm Morwen."))
        })
    }),
    ("scene_mailbox", || upto("hunter_stays", 9.0, "There's nobody in it")),
    ("scene_box", || upto("morwen_talk1", 20.0, "There's a man")),
    ("scene_fuse", || upto("morwen_talk5", 21.0, "...")),
    ("scene_goodbye", || upto("hunter_goes", 8.0, "I'm very well")),
    ("town_morwen", || {
        let mut r = lodging(9.9).at(Town, 46, 42, Dir::Right);
        // on the first morning that she's out with him
        r.settle();
        while r.g.w.ward().is_none_or(|n| n.map != Town) {
            r.g.w.day += 1;
            r.g.w.weather = Weather::Sun;
            (r.g.w.lodger, r.g.w.ward) = (None, None);
            r.settle()
        }
        let (x, y) = r.g.w.ward().map(|n| (n.x, n.y)).unwrap();
        (r.g.w.p.x, r.g.w.p.y) = (x - 30.0, y + 20.0);
        done(r)
    }),
    ("inn_torsten", || done(lodging(20.5).at(Inn, 33, 15, Dir::Left))),
    ("wood_torsten", || {
        // on the first day that he isn't down the mine
        let mut r = lodging(13.0).at(Forest, 36, 30, Dir::Left);
        r.settle();
        while r.g.w.lodger().is_none() {
            r.g.w.day += 1;
            r.g.w.lodger = None;
            r.settle()
        }
        let n = r.g.w.lodger().unwrap();
        let (x, y) = (n.x, n.y);
        (r.g.w.p.x, r.g.w.p.y) = (x - 40.0, y + 8.0);
        done(r)
    }),
    ("mine_torsten", || {
        let mut r = lodging(13.0);
        r.g.w.stats.insert("hunter_hired".into(), r.g.w.day + 1);
        r.g.w.flags.insert("fighting".into());
        r.g.w.deepest = 50;
        r.g.w.enter_floor(47);
        for _ in 0..900 {
            r.g.w.p.health = r.g.w.p.max_health;
            r.step();
            if r.g.w.mine.as_ref().is_some_and(|m| m.friend.as_ref().is_some_and(|f| (0.06..0.18).contains(&f.swing))) {
                break;
            }
        }
        r
    }),
    ("camp_hunter", || done(hunted(0).at(Forest, 37, 30, Dir::Left))),
    ("hush_signs", || done(hunted(2).at(Hush, 27, 29, Dir::Right))),
    ("hole_stairs", || {
        let mut r = hunted(8);
        r.g.w.flags.insert("unsaid_done".into());
        r.g.w.min = 800.0;
        done(r.at(Listening, 5, 6, Dir::Left))
    }),
    ("under_stairs", || {
        let mut r = under();
        (r.g.w.p.x, r.g.w.p.y) = (24.5 * 16.0, 10.5 * 16.0);
        r.run(4);
        r
    }),
    ("morwen_claws", || bout(0, 2, 0.2, 90)),
    ("morwen_quills", || bout(1, 1, 0.9, 50)),
    ("morwen_swoop", || bout(2, 5, 0.8, 50)),
    ("morwen_scream", || bout(3, 1, 0.95, 20)),
    ("morwen_feed", || bout(4, 2, 0.3, 50)),
    ("fen_low", || low_fen(0, (47, 27), 11.0)),
    ("fen_low_north", || low_fen(1, (48, 17), 10.0)),
    ("fen_low_east", || low_fen(2, (55, 27), 15.0)),
    ("fen_low_ice", || low_fen(3, (43, 21), 12.0)),
    ("fen_low_land", || low_fen(0, (18, 9), 12.0)),
    ("reed_digging", || reedmere(1, 0, (47, 27), 11.0)),
    ("reed_green", || reedmere(2, 0, (47, 27), 10.0)),
    ("reed_raising", || reedmere(3, 0, (43, 20), 12.0)),
    ("reed_blue", || reedmere(4, 1, (41, 20), 12.0)),
    ("reed_north", || reedmere(12, 1, (48, 17), 10.0)),
    ("reed_east", || reedmere(12, 2, (55, 27), 15.0)),
    ("reed_south", || reedmere(12, 0, (48, 33), 12.0)),
    ("reed_west", || reedmere(12, 1, (40, 25), 12.0)),
    ("reed_snow_west", || reedmere(12, 3, (40, 20), 12.0)),
    ("reed_snow_east", || reedmere(12, 3, (55, 27), 12.0)),
    ("reed_snow_north", || reedmere(12, 3, (48, 17), 12.0)),
    ("reed_ice", || reedmere(12, 3, (46, 24), 12.0)),
    ("reed_night", || reedmere(12, 2, (47, 26), 20.5)),
    ("reed_notice", || {
        let mut r = reedmere(2, 0, (52, 22), 10.0);
        r.g.w.works.insert("reed_blue".into(), Default::default());
        done(r.at(Fen, 52, 22, Dir::Up))
    }),
    ("ui_reed_blue", || reed_plans("reed_blue", 2)),
    ("ui_reed_chapel", || reed_plans("reed_chapel", 6)),
    ("ui_reed_oake", || reed_plans("reed_oake", 8)),
    ("ui_reed_rest", || reed_plans("reed_rest", 10)),
    ("ui_reed_green", || reed_plans("reed_green", 0)),
    ("ui_reed_withy", || reed_plans("reed_withy", 4)),
    ("ui_map_reed", || {
        let mut r = reedmere(12, 1, (47, 26), 10.0);
        r.open(Menu::Bag(Tab::Map));
        r
    }),
    ("bluedoor", || done(reedmere(12, 1, (40, 20), 10.0).at(BlueDoor, 6, 9, Dir::Up))),
    ("withys", || {
        let mut r = reedmere(12, 1, (40, 20), 8.6);
        let w = &mut r.g.w;
        w.day += 1;
        w.place_npcs_for_day();
        done(r.at(Withys, 6, 9, Dir::Up))
    }),
    ("scene_reed_begins", || upto("reed_begins", 11.0, "It's mud")),
    ("scene_reed_green", || upto("built_reed_green", 11.0, "It's TICKLY")),
    ("scene_reed_blue", || upto("built_reed_blue", 20.0, "Put it down")),
    ("scene_reed_withy", || upto("built_reed_withy", 11.0, "Barnaby Quill")),
    ("scene_reed_chapel", || upto("built_reed_chapel", 11.0, "Who's going to")),
    ("scene_reed_oake", || upto("built_reed_oake", 11.0, "I've smelled")),
    ("scene_reed_rest", || upto("built_reed_rest", 19.0, "Thirty-one")),
    ("sluice_in", || drains(1, (9, 30), &[])),
    ("sluice_high", || drains(2, (20, 12), &[])),
    ("sluice_low", || drains(0, (32, 21), &[])),
    ("sluice_mid", || drains(1, (12, 12), &[])),
    ("sluice_pump", || drains(0, (34, 30), &[])),
    ("sluice_raft", || drains(1, (47, 31), &[])),
    ("sluice_gate", || drains(1, (50, 7), &["eel_gone", "sluice_grate", "bell_found", "sluice_shut"])),
    ("sluice_bell", || drains(1, (50, 8), &["eel_gone", "sluice_grate"])),
    ("eel_swim", || eel(sim::mine::GONE, 9, 0.5)),
    ("eel_rise", || eel(sim::mine::WIND, 0, 0.7)),
    ("eel_lunge", || eel(sim::mine::STRIKE, 0, 0.8)),
    ("eel_rest", || eel(sim::mine::REST, 0, 0.3)),
    ("eel_slap", || eel(sim::mine::WIND, 2, 0.7)),
    ("eel_dry", || {
        let mut r = drains(1, (46, 7), &["sluice_grate"]);
        r.g.w.interact(sim::mine::sluice::PADDLES[0]);
        (r.g.w.p.x, r.g.w.p.y) = (46.0 * 16.0, 15.0 * 16.0);
        r.run(200);
        r
    }),
    ("under", || {
        let mut r = under();
        r.g.w.p.y -= 50.0;
        r.run(60);
        r
    }),
    ("duel_spin", || {
        duel(|s| {
            s.pc > 0
                && matches!(s.duel.beast.as_deref(), Some("rear" | "throw"))
                && s.actors.iter().any(|a| a.spin && a.swing > 0.1 && a.swing < 0.22)
        })
    }),
    ("duel_leap", || duel(|s| s.duel.beast.as_deref() == Some("lunge") && s.duel.since > 0.12)),
    ("duel_scream", || duel(|s| s.duel.beast.as_deref() == Some("scream") && s.duel.since > 0.8)),
    ("duel_cut", || duel(|s| s.duel.beast.as_deref() == Some("held") && s.actors.iter().any(|a| a.z > 40.0))),
    ("duel_split", || duel(|s| s.duel.beast.as_deref() == Some("split") && s.duel.since > 1.25)),
    ("briar", || done(Rig::world(1, 14, 11.0).at(Forest, 6, 30, Dir::Left))),
    ("hush_road", || done(hush().at(Hush, 37, 21, Dir::Left))),
    ("hush_court", || done(hush().at(Hush, 20, 17, Dir::Up))),
    ("hush_south", || done(hush().at(Hush, 25, 27, Dir::Down))),
    ("hush_winter", || {
        let mut r = hush();
        r.g.w.day = 112 + 3 * 28 + 9;
        done(r.at(Hush, 20, 17, Dir::Up))
    }),
    ("listening", || done(hush().at(Listening, 11, 7, Dir::Up))),
    ("fen_gate", || done(fen(2, 17.0).at(Forest, 59, 44, Dir::Down))),
    ("scene_fen_bell", || upto("fen_bell", 18.0, "People from the town don't")),
    ("scene_fen_opens", || upto("fen_opens", 19.0, "You say a lot")),
    ("scene_fen_found", || upto("fen_found", 10.0, "We could see your lamp")),
    ("scene_fen_ice", || upto("fen_ice", 14.0, "It's cold out here")),
    ("scene_sluice_cracks", || upto("sluice_cracks", 11.0, "That was the Lambs")),
    ("scene_sluice_bank", || upto("sluice_cracks", 11.0, "There's a hole in the bank")),
    ("scene_sluice_low", || upto("sluice_low", 10.0, "...Ours was blue")),
    ("scene_sluice_end", || upto("sluice_low", 10.0, "You could stand in one")),
    ("scene_fen_lamps", || upto("fen_lamps", 17.5, "Somebody rang")),
    ("scene_fen_lit", || upto("fen_lamps", 17.5, "We didn't look away")),
    ("scene_fen_inn", || upto("fen_inn", 20.0, "He plays it")),
    ("fen_landing", || done(fen(2, 10.0).at(Fen, 15, 8, Dir::Down))),
    ("fen_house", || done(fen(2, 10.0).at(Fen, 12, 23, Dir::Left))),
    ("fen_bell", || done(fen(2, 17.5).at(Fen, 38, 24, Dir::Up))),
    ("fen_roofs", || done(fen(1, 12.0).at(Fen, 46, 14, Dir::Down))),
    ("fen_east", || done(fen(0, 10.0).at(Fen, 53, 22, Dir::Right))),
    ("fen_peat", || done(fen(1, 10.0).at(Fen, 16, 40, Dir::Left))),
    ("fen_ice", || {
        let mut r = fen(3, 13.0).at(Fen, 46, 30, Dir::Up);
        r.g.w.holes.extend([(44, 29), (48, 31)]);
        done(r)
    }),
    ("fen_night", || done(fen(3, 20.0).at(Fen, 20, 26, Dir::Up))),
    ("stilts", || done(fen(2, 10.0).at(Stilts, 8, 9, Dir::Up))),
    ("tent", || done(Rig::world(4, 9, 22.0).at(Tent, 8, 7, Dir::Up))),
    ("lodge_outside", || done(Rig::world(0, 9, 11.0).at(Town, 54, 71, Dir::Up))),
    ("orchard", || done(Rig::world(0, 9, 11.0).at(Town, 81, 81, Dir::Up))),
    ("river_mouth", || done(Rig::world(1, 9, 11.0).at(Beach, 11, 15, Dir::Left))),
    ("waterfall", || done(Rig::world(0, 9, 11.0).at(Mountain, 22, 33, Dir::Left))),
    ("toadstools", || done(Rig::world(0, 9, 11.0).at(Forest, 23, 14, Dir::Down))),
    ("hidden_cottage", || done(Rig::world(0, 9, 11.0).at(Forest, 15, 30, Dir::Up))),
    ("graveyard_night", || done(Rig::world(2, 9, 21.0).at(Town, 13, 19, Dir::Up))),
    ("graveyard_snow", || done(Rig::world(3, 9, 14.0).at(Town, 13, 19, Dir::Up))),
    ("mountain_springs", || done(Rig::world(1, 9, 10.0).at(Mountain, 19, 24, Dir::Up))),
    ("mountain_hermitage", || done(Rig::world(3, 9, 10.0).at(Mountain, 9, 19, Dir::Up))),
    ("inn", || evening(2, 19.0, 14, 8)),
    ("clock_aside", || done(Rig::world(0, 9, 11.0).at(Museum, 28, 3, Dir::Down))),
    ("inn_upstairs", || done(Rig::world(0, 2, 22.8).at(InnUp, 12, 10, Dir::Up))),
    ("inn_supper", || evening(3, 19.5, 27, 8)),
    ("inn_friday", || {
        let mut r = evening(5, 20.0, 13, 8);
        r.g.w.cheer_in = 99.0;
        r.run(6);
        r
    }),
    ("inn_toast", || {
        let mut r = evening(5, 20.0, 21, 8);
        r.g.w.cheer = 2.0;
        r.g.w.cheer_in = 99.0;
        r.run(12);
        r
    }),
    ("carpenter", || done(Rig::world(0, 9, 11.0).at(Carpenter, 7, 12, Dir::Up))),
    ("ranch", || done(Rig::world(0, 9, 11.0).at(Ranch, 6, 10, Dir::Up))),
    ("beachhut", || done(Rig::world(0, 9, 11.0).at(BeachHut, 7, 10, Dir::Up))),
    ("hermitage", || done(Rig::world(0, 9, 11.0).at(Hermitage, 5, 8, Dir::Up))),
    ("inn_up", || done(Rig::world(0, 9, 11.0).at(InnUp, 14, 9, Dir::Up))),
    ("store", || done(Rig::world(0, 9, 11.0).at(Store, 6, 17, Dir::Up))),
    ("smithy", || done(Rig::world(0, 9, 11.0).at(Smithy, 16, 14, Dir::Up))),
    ("museum", || hall(31, 15, 2)),
    ("museum_empty", || hall(31, 15, 99)),
    ("museum_relics", || hall(32, 9, 0)),
    ("museum_stones", || hall(10, 15, 3)),
    ("museum_fish", || hall(10, 7, 0)),
    ("museum_flora", || hall(54, 8, 4)),
    ("museum_insects", || hall(54, 15, 3)),
    ("bugs_day", || {
        insects(
            1,
            9,
            11.0,
            Town,
            (44, 44),
            &["peacock_butterfly", "ladybird", "grasshopper", "bumblebee", "emperor_dragonfly", "rose_chafer"],
        )
    }),
    ("bugs_night", || {
        insects(1, 10, 21.5, Forest, (41, 31), &["firefly", "hawk_moth", "firefly", "stag_beetle", "firefly", "field_cricket"])
    }),
    ("bugs_snow", || {
        insects(
            3,
            10,
            13.0,
            Forest,
            (41, 31),
            &["snow_fly", "snow_flea", "winter_gnat", "sleepy_wasp", "frost_moth", "december_moth"],
        )
    }),
    ("bugs_net", || {
        let mut r = insects(1, 9, 11.0, Town, (44, 44), &["bumblebee"]);
        r.g.w.set_bug("peacock_butterfly", 44.0 * 16.0 + 26.0, 44.0 * 16.0 + 8.0);
        r.g.w.p.dir = Dir::Right;
        r.g.w.swing(it("net"), (45, 44), 0);
        r.run(8);
        r
    }),
    ("talk_lampbean", || {
        let mut r = Rig::world(1, 20, 11.0).at(Town, 60, 40, Dir::Down);
        r.g.w.p.inv[0] = Some(Stack::new(it("lampbean"), 1));
        r.g.w.p.sel = 0;
        r.g.w.gift(sim::data::npc_ix("greta").unwrap());
        r.settle();
        r
    }),
    ("manor", || done(Rig::world(0, 9, 11.0).at(Manor, 7, 7, Dir::Up))),
    ("clinic", || done(Rig::world(0, 9, 11.0).at(Clinic, 4, 17, Dir::Up))),
    ("witchhut", || done(Rig::world(0, 9, 11.0).at(WitchHut, 5, 6, Dir::Up))),
    ("mine_1", || floor(3)),
    ("mine_2", || floor(24)),
    ("mine_3", || floor(46)),
    ("mine_4", || floor(67)),
    ("mine_5", || floor(88)),
    ("mine_rift", || bridge(6, G::Chasm)),
    ("mine_river", || bridge(21, G::Water)),
    ("mine_roots", || bridge(41, G::Chasm)),
    ("mine_lava", || bridge(61, G::Lava)),
    ("mine_deep", || bridge(81, G::Chasm)),
    ("fishing", || {
        let mut r = Rig::world(1, 9, 10.0).at(Beach, 33, 35, Dir::Down).with(|w| w.p.sel = 6);
        r.settle();
        r.hold(Act::Use, 40);
        for _ in 0..3000 {
            if r.g.w.fishing.as_ref().is_some_and(|f| f.phase == sim::fishing::Phase::Bite) {
                r.tap(Act::Use);
                break;
            }
            if r.g.w.fishing.is_none() {
                r.hold(Act::Use, 40)
            }
            r.step()
        }
        r.run(50);
        r
    }),
    ("fishing_run", || angler(Dir::Right, (36, 35))),
    ("fishing_up", || angler(Dir::Up, (30, 34))),
    ("fishing_left", || angler(Dir::Left, (29, 35))),
    ("cut_flood", || {
        let mut r = Rig::world(1, 9, 19.0);
        r.g.w.day = 2 * 112 + 70;
        r.g.w.start_event("the_flood");
        // on until the water is up and there is a boat on it
        for _ in 0..2400 {
            if r.g.w.scene.is_none() || r.g.talk.as_ref().is_some_and(|t| t.text.starts_with("Ye can't row")) {
                break;
            }
            if r.g.talk.is_some() {
                r.tap(Act::Interact)
            }
            r.step();
        }
        r.run(90);
        r
    }),
    ("talk", || {
        let mut r = Rig::world(0, 9, 11.0).at(Town, 60, 45, Dir::Down);
        let i = r.meet("mina");
        r.g.w.talk(i);
        r.run(200);
        r
    }),
    ("talk_postman", || {
        let mut r = Rig::world(1, 9, 11.0).at(PostOffice, 6, 11, Dir::Up);
        let i = sim::data::npc_ix("rufus").unwrap();
        r.g.w.npcs[i].met = true;
        r.g.w.npcs[i].points = 400;
        r.g.w.talk(i);
        r.run(200);
        r
    }),
    ("festival", || fest(Rig::world(0, 24, 11.0).at(Forest, 41, 33, Dir::Up))),
    ("festival_lights", || fest(Rig::world(1, 28, 20.5).at(Beach, 41, 17, Dir::Down))),
    ("festival_stars", || {
        let mut r = fest(Rig::world(1, 18, 21.5).at(Mountain, 46, 18, Dir::Down));
        r.g.w.fest_start(None);
        r.run(420);
        r
    }),
    ("festival_starfeast", || fest(Rig::world(3, 25, 13.0).at(Town, 58, 47, Dir::Up))),
    ("menu_bag", || tab(Tab::Items)),
    ("menu_armour", || {
        let mut r = tab(Tab::Items);
        for (i, id) in ["bell_helm", "silver_mail", "cinder_boots"].into_iter().enumerate() {
            r.g.w.p.worn[i] = Some(it(id))
        }
        for id in ["gold_helm", "bark_mail", "moss_slippers", "gold_broadsword", "pale_hood"] {
            r.g.w.p.give(Stack::new(it(id), 1));
        }
        for _ in 0..3 {
            r.tap(Act::Down)
        }
        r.run(20);
        r
    }),
    ("menu_craft", || tab(Tab::Craft)),
    ("menu_skills", || tab(Tab::Skills)),
    ("menu_people", || tab(Tab::People)),
    ("menu_journal", || tab(Tab::Journal)),
    ("menu_finds", || tab(Tab::Finds)),
    ("menu_map", || tab(Tab::Map)),
    ("map_town", || {
        let mut r = Rig::world(2, 9, 11.0).at(Town, 60, 45, Dir::Down).with(lived_in);
        r.settle();
        r.open(Menu::Bag(Tab::Map));
        r
    }),
    ("map_hover", || {
        let mut r = Rig::world(2, 9, 11.0).at(Town, 60, 45, Dir::Down).with(lived_in);
        r.settle();
        r.open(Menu::Bag(Tab::Map));
        r.run(2);
        r.point(870.0, 354.0);
        r
    }),
    ("map_find", || {
        let mut r = Rig::world(2, 9, 11.0).at(Town, 60, 45, Dir::Down).with(lived_in);
        r.settle();
        r.open(Menu::Bag(Tab::Map));
        r.run(2);
        r.point(240.0, 604.0);
        r.run(2);
        r
    }),
    ("map_forest", || {
        let mut r = Rig::world(0, 9, 11.0).at(Forest, 41, 30, Dir::Down).with(lived_in);
        r.settle();
        r.open(Menu::Bag(Tab::Map));
        r
    }),
    ("map_beach", || {
        let mut r = Rig::world(1, 9, 11.0).at(Beach, 38, 15, Dir::Down).with(lived_in);
        r.settle();
        r.open(Menu::Bag(Tab::Map));
        r
    }),
    ("map_cove", || {
        let mut r = Rig::world(1, 9, 11.0).at(Cove, 26, 22, Dir::Down).with(lived_in);
        r.settle();
        r.open(Menu::Bag(Tab::Map));
        r
    }),
    ("map_hush", || {
        let mut r = hush().at(Hush, 20, 17, Dir::Up).with(lived_in);
        r.settle();
        r.open(Menu::Bag(Tab::Map));
        r
    }),
    ("map_fen", || {
        let mut r = fen(2, 10.0).at(Fen, 20, 23, Dir::Up).with(lived_in);
        r.settle();
        r.open(Menu::Bag(Tab::Map));
        r
    }),
    ("map_mountain", || {
        let mut r = Rig::world(3, 9, 11.0).at(Mountain, 33, 16, Dir::Down).with(lived_in);
        r.settle();
        r.open(Menu::Bag(Tab::Map));
        r
    }),
    ("menu_system", || tab(Tab::System)),
    ("ui_shop", || ui(Ui::Shop("store".into()))),
    ("ui_cook", || ui(Ui::Cook)),
    ("ui_forge", || {
        let mut r = ui(Ui::Forge);
        r.g.w.p.xp[sim::data::S_COMBAT] = 3300;
        for (k, n) in [("silver_bar", 12), ("coal", 30), ("sap", 40), ("fiber", 60), ("hardwood", 9)] {
            r.g.w.p.give(Stack::new(it(k), n));
        }
        for _ in 0..3 {
            r.tap(Act::Right)
        }
        r.run(20);
        r
    }),
    ("ui_mail", || {
        let mut r = ui(Ui::Radio).with(friends).with(letters);
        r.open(Menu::Of(Ui::Mail));
        r
    }),
    ("ui_post", || {
        let mut r = ui(Ui::Radio).with(|w| w.day = 65).with(friends);
        r.open(Menu::Of(Ui::Cards));
        r
    }),
    ("ui_calendar", || {
        let mut r = ui(Ui::Radio).with(friends).with(|w| w.post.heard.extend(DATA.fests.iter().map(|f| f.id.clone())));
        r.open(Menu::Of(Ui::Calendar));
        r
    }),
    ("postoffice", || done(Rig::world(1, 9, 11.0).at(PostOffice, 7, 12, Dir::Up))),
    ("town_post", || {
        let mut r = Rig::world(0, 9, 11.0).at(Town, 46, 41, Dir::Down).with(lived_in);
        r.settle();
        r
    }),
    ("farm_mailbox", || {
        let mut r = Rig::world(0, 9, 11.0).at(Farm, 43, 21, Dir::Left).with(lived_in).with(letters);
        r.settle();
        r
    }),
    ("ui_radio", || ui(Ui::Radio)),
    ("ui_board", || ui(Ui::Board)),
    ("ui_notices", || {
        let mut r = Rig::world(0, 20, 11.0).at(Inn, 17, 2, Dir::Up).with(friends);
        r.settle();
        r.open(Menu::Of(Ui::Board));
        r
    }),
    ("quests_story", || quests(1, 0)),
    ("quests_reward", || quests(0, 0)),
    ("people_story", || known(&[("maren", 6), ("silas", 3)], "maren")),
    ("people_story_gaps", || known(&[("silas", 4), ("barnaby", 0)], "silas")),
    ("people_new", || {
        let mut r = known(&[("maren", 2)], "maren");
        r.g.mem.sub = 0;
        r.run(3);
        r
    }),
    ("people_card", || {
        let mut r = known(&[("maren", 2)], "maren");
        r.g.menu = None;
        r.g.w.stats.insert(format!("tale_{}", sim::data::npc_ix("maren").unwrap()), 3);
        r.run(140);
        r
    }),
    ("quests_told", || quests(5, 1)),
    ("quests_follow", || {
        let mut r = quests(0, 0);
        r.g.menu = None;
        r.run(20);
        r
    }),
    ("quests_done_card", || {
        let mut r = Rig::world(1, 9, 11.0).at(Town, 57, 50, Dir::Down).with(lived_in);
        r.g.w.quests.clear();
        r.g.w.rewards.clear();
        r.g.w.quests.push("start_till".into());
        r.g.w.stats.insert("till".into(), 9);
        r.g.w.check_quests();
        r.run(60);
        r
    }),
    ("ui_errands", || {
        let mut r = Rig::world(0, 20, 11.0).at(Inn, 17, 2, Dir::Up).with(friends).with(|w| {
            for e in ["neil", "jug", "quest"] {
                w.take_errand(e);
            }
        });
        r.settle();
        r.open(Menu::Bag(Tab::Journal));
        r
    }),
    ("board_harbour", || done(Rig::world(0, 20, 11.0).at(Town, 85, 49, Dir::Up))),
    ("mine_loot", || {
        let mut r = Rig::world(1, 9, 13.0).with(lived_in);
        r.g.w.enter_floor(62);
        r.g.w.set_loot_for_show();
        r.settle();
        r
    }),
    ("tool_axe", || swings::swing("axe", 2, Dir::Right, 3, 13)),
    ("tool_pick", || swings::swing("pick", 4, Dir::Down, 3, 13)),
    ("tool_hoe", || swings::swing("hoe", 1, Dir::Right, 1, 12)),
    ("tool_scythe", || swings::swing("scythe", 0, Dir::Down, 1, 12)),
    ("can_low", || {
        let mut r = Rig::world(0, 9, 11.0).at(Farm, 33, 20, Dir::Up);
        r.g.w.p.water = 5;
        r.g.w.p.sel = 1;
        done(r)
    }),
    ("tool_can", || swings::swing("can", 2, Dir::Right, 1, 18)),
    // things that have just come loose, some in the air, and a full bag so that they stay
    ("loose", || {
        let mut r = Rig::world(1, 9, 11.0).at(Farm, 45, 26, Dir::Up).with(|w| {
            for (x, y) in (38..53).flat_map(|x| (18..29).map(move |y| (x, y))) {
                w.remove(Farm, x, y);
                w.soil.remove(&(x, y));
            }
            w.put(Farm, 45, 24, Obj::Tree { kind: 0, stage: 4, hp: 1, fruit: 0, age: 0 });
            w.put(Farm, 41, 25, Obj::Rock { kind: 1, hp: 1 });
            w.put(Farm, 49, 25, Obj::Forage(it("daffodil")));
            for (i, s) in w.p.inv.iter_mut().enumerate() {
                *s = Some(Stack { q: 3, ..Stack::new(ItemId(i as u16), 1) })
            }
        });
        r.g.w.perform(it("axe"), (45, 24), 0);
        r.g.w.interact((49, 25));
        r.run(70);
        r.g.w.pick(41, 25, 0, false);
        r.run(11);
        done(r)
    }),
    // whoever is behind a tree shows through all of it, and a stick shows through a bush
    ("behind", || {
        let mut r = Rig::world(1, 9, 11.0).at(Farm, 45, 22, Dir::Down).with(|w| {
            for (x, y) in (36..56).flat_map(|x| (16..29).map(move |y| (x, y))) {
                w.remove(Farm, x, y);
                w.soil.remove(&(x, y));
            }
            w.put(Farm, 45, 24, Obj::Tree { kind: 0, stage: 4, hp: 9, fruit: 0, age: 0 });
            for p in w.map(Farm).props.iter().filter(|p| matches!(&*p.kind, "bush" | "hydrangea")).cloned().collect::<Vec<_>>() {
                if !w.tile_blocked(Farm, p.x, p.y - 1, false) {
                    w.put(Farm, p.x, p.y - 1, Obj::Twig)
                }
            }
        });
        r.run(5);
        done(r)
    }),
    // what a farmer puts up only because it looks nice
    ("garden_summer", || done(Rig::world(1, 9, 11.0).at(Farm, 47, 30, Dir::Down).with(garden))),
    // a bath of your own has visitors, now and then: one in five of these has one
    ("garden_birds", || {
        done(Rig::world(0, 9, 11.0).at(Farm, 47, 33, Dir::Down).with(|w| {
            garden(w);
            for (x, y) in (40..=54).step_by(2).flat_map(|x| [22, 25, 28].map(|y| (x, y))) {
                w.put(Farm, x, y, Obj::Deco(it("bird_bath")))
            }
        }))
    }),
    ("garden_autumn", || done(Rig::world(2, 9, 16.0).at(Farm, 47, 26, Dir::Up).with(garden))),
    ("garden_winter", || done(Rig::world(3, 9, 11.0).at(Farm, 47, 30, Dir::Down).with(garden))),
    ("garden_night", || done(Rig::world(0, 9, 21.5).at(Farm, 47, 28, Dir::Up).with(garden))),
    // everything that can be set down, in rows
    ("set_down", || {
        let mut r = Rig::world(1, 9, 11.0).at(Farm, 45, 27, Dir::Down).with(|w| {
            for (x, y) in (32..58).flat_map(|x| (16..32).map(move |y| (x, y))) {
                w.remove(Farm, x, y);
                w.soil.remove(&(x, y));
            }
            let all = (0..DATA.items.len() as u16).map(ItemId).filter(|i| matches!(i.def().cat, Cat::Machine | Cat::Decor));
            for (i, id) in all.enumerate() {
                let (x, y) = (38 + i as i32 % 8 * 2, 19 + i as i32 / 8 * 3);
                let o = match id.key() {
                    "chest" => Obj::Chest(vec![None; 36]),
                    _ if id.def().cat == Cat::Decor => Obj::Deco(id),
                    _ => Obj::Machine { id, input: None, out: None, left: 0.0 },
                };
                w.put(Farm, x, y, o)
            }
        });
        r.run(5);
        done(r)
    }),
    ("fight_sword", || fight::moment(8, "sword", false, 9, 2)),
    ("fight_slam", || fight::moment(50, "root_maul", true, 30, 3)),
    ("fight_wand", || fight::moment(30, "tide_caller", true, 26, 4)),
    ("fight_fire", || fight::moment(70, "ember_brand", true, 22, 5)),
    ("fight_light", || fight::moment(92, "first_light", true, 26, 6)),
    ("fight_gloam", || fight::moment(100, "keepers_glaive", true, 22, 1)),
    ("ui_arms", || {
        let mut r = Rig::world(1, 9, 13.0).with(lived_in).with(|w| {
            for (i, b) in sim::arms::BLADES.iter().enumerate() {
                w.p.inv[i] = Some(Stack::new(it(b.id), 1))
            }
        });
        r.settle();
        r.open(Menu::Bag(Tab::Items));
        r.tap(Act::Right);
        r.tap(Act::Right);
        r
    }),
    ("board_mine", || done(Rig::world(0, 20, 11.0).at(Mountain, 24, 15, Dir::Up))),
    ("ui_ship", || ui(Ui::Ship)),
    ("ui_museum", || {
        let mut r = ui(Ui::Museum(23)).with(|w| {
            let all = sim::museum::SETS.iter().flat_map(|s| &s.items);
            w.museum.extend(all.enumerate().filter(|(i, _)| i % 4 > 0 || *i > 118).map(|i| i.1.key().to_string()));
            for (i, id) in
                ["old_coin", "moonstone", "net", "stag_beetle", "peacock_butterfly", "wick_shears"].into_iter().enumerate()
            {
                w.museum.remove(id);
                w.p.inv[i] = Some(Stack::new(it(id), 1))
            }
        });
        r.settle();
        r
    }),
    ("ui_perks", || ui(Ui::Perks)),
    ("ui_shrine", || ui(Ui::Shrine)),
    ("ui_lift", || ui(Ui::Lift)),
    ("ui_sleep", || ui(Ui::Sleep)),
    ("ui_smith", || ui(Ui::Smith)),
    ("ui_build", || ui(Ui::Build)),
    ("ui_furniture", || workshop(1, 1)),
    ("ui_furniture_wait", || workshop(1, 3)),
    ("ui_furniture_single", || workshop(1, 5)),
    ("ui_decorating", || workshop(2, 0)),
    ("ui_outside", || workshop(3, 0)),
    ("ui_ranch", || ui(Ui::Ranch)),
    ("ui_summary", || ui(Ui::DaySummary)),
    ("ui_chest", || {
        let mut r = Rig::world(1, 9, 11.0).at(Farm, 40, 25, Dir::Right).with(lived_in).with(|w| {
            w.remove(Farm, 41, 25);
            let mut v = vec![None; 36];
            for (i, d) in DATA.items.iter().skip(40).take(17).enumerate() {
                v[i * 2] = Some(Stack::new(it(&d.id), 3 + i as u32))
            }
            w.put(Farm, 41, 25, Obj::Chest(v))
        });
        r.settle();
        r.open(Menu::Of(Ui::Chest(Farm, 41, 25)));
        r
    }),
    ("note", || menu(Menu::Note(DATA.items.iter().find(|i| i.id == "odile_letter").map(|i| i.desc.clone()).unwrap_or_default()))),
    ("deck_play", || {
        let mut r = Rig::world(1, 9, 11.0).at(Farm, 47, 23, Dir::Down).with(lived_in).device(Device::Deck);
        r.i.screen = (1280, 800);
        r.settle();
        r
    }),
    ("deck_bag", || {
        let mut r = Rig::world(1, 9, 11.0).at(Farm, 47, 23, Dir::Down).with(lived_in).device(Device::Deck);
        r.i.screen = (1280, 800);
        r.settle();
        r.open(Menu::Bag(Tab::Items));
        r
    }),
    ("small_window", || {
        let mut r = Rig::world(1, 9, 11.0).at(Farm, 47, 23, Dir::Down).with(lived_in);
        r.i.screen = (854, 480);
        r.settle();
        r.open(Menu::Bag(Tab::Craft));
        r
    }),
];

/// Somebody on the pier with a fish on the line, pulling hard.
fn angler(dir: Dir, at: (i32, i32)) -> Rig {
    let mut r = Rig::world(1, 9, 17.0).at(MapId::Beach, at.0, at.1, dir).with(|w| w.p.sel = 6);
    r.settle();
    let w = &mut r.g.w;
    w.begin_cast();
    let (dx, dy) = dir.v();
    let f = w.fishing.as_mut().unwrap();
    (f.phase, f.t, f.strain, f.vigour, f.perfect) = (sim::fishing::Phase::Reel, 0.5, 0.7, 0.6, false);
    f.cast = (f.from.0 + dx as f32 * 64.0, f.from.1 + dy as f32 * 64.0);
    (f.act, f.left) = (sim::fishing::Move::Run(1), 1.2);
    w.collection.extend(DATA.fish.iter().map(|f| (f.item.key().to_string(), 1)));
    r.i.press(Act::Use);
    r.run(8);
    r
}

/// A few mornings' post, unopened.
fn letters(w: &mut World) {
    for id in ["toby", "nettie", "hesper", "oswin"] {
        let i = sim::data::npc_ix(id).unwrap();
        w.npcs[i].met = true;
        w.npcs[i].points = 900;
    }
    let day = w.day;
    for k in 0..4 {
        w.day = day - 3 + k;
        w.morning_post()
    }
}

/// On through whatever is being said, up to the line that starts like this.
fn reading(mut r: Rig, line: &str) -> Rig {
    for _ in 0..12000 {
        if r.g.w.scene.is_none() || r.g.talk.as_ref().is_some_and(|t| t.text.starts_with(line)) {
            break;
        }
        if r.g.talk.is_some() {
            r.tap(Act::Interact)
        }
        r.step();
    }
    r.run(90);
    r
}
/// Somebody has come to supper.
fn supper(who: &str, line: &str) -> Rig {
    let mut r = Rig::world(2, 9, 18.5).with(lived_in);
    let w = &mut r.g.w;
    w.stats.insert("supper_guest".into(), sim::data::npc_ix(who).unwrap() as u32);
    w.stats.insert("supper_day".into(), w.day + 1);
    w.p.inv[9] = Some(sim::Stack::new(sim::data::it("pumpkin_soup"), 2));
    let mut r = r.at(FarmHouse, 8, 7, Dir::Down);
    for _ in 0..10 {
        r.step()
    }
    reading(r, line)
}

/// Somebody saying something, with that on their face and behind it.
fn feeling(who: &str, mood: &str) -> Rig {
    let mut r = Rig::world(0, 9, 11.0).at(Town, 60, 50, Dir::Down);
    r.settle();
    r.g.queue.push_back(game::hud::Talk { who: Some(who.into()), mood: mood.into(), text: "...".into(), ..Default::default() });
    r.settle();
    r
}

/// The same on a 4K screen.
fn wide(mut r: Rig) -> Rig {
    r.i.screen = (3840, 2160);
    r.settle();
    r
}

/// A scene from its beginning to the line that starts like this.
fn upto(id: &str, hour: f32, line: &str) -> Rig {
    let season = match id {
        "fen_ice" | "fen_lamps" => 3,
        _ if id.starts_with("fen_") => 2,
        _ => 0,
    };
    let mut r = Rig::world(season, 20, hour);
    if id == "hole_ends" {
        r.g.w.flags.insert("hole_dug".into());
    }
    if sim::DATA.events.iter().any(|e| e.id == id && (sim::reel::part(e) == "Sixty-six steps" || id.starts_with("late_"))) {
        r.g.w = sim::reel::stage(id);
        r.g.w.scene = None;
        r.g.w.flags.insert("arrived".into());
    }
    if id == "sluice_low" {
        r.g.w.flags.insert("fen_low".into());
    }
    if season > 0 && !matches!(id, "fen_bell" | "fen_opens") {
        r.g.w.flags.insert("fen_open".into());
    }
    for f in ["varley_here", "varley_mast"].iter().take(if id == "varley_comes" { 0 } else { 2 }) {
        r.g.w.flags.insert(f.to_string());
    }
    if id.contains("reed_") {
        for f in ["fen_done", "fen_lit", "fen_low", "fen_seen", "sluice_shut"] {
            r.g.w.flags.insert(f.into());
        }
        let n = sim::reed::REED.iter().position(|s| id == format!("built_{}", s.id)).map_or(0, |i| i * 2 + 2);
        mend(&mut r.g.w, n)
    }
    if id.starts_with("hunter") && id != "hunter_comes" {
        r.g.w.flags.insert("hunter_here".into());
    }
    r.g.w.start_event(id);
    for _ in 0..12000 {
        if r.g.w.scene.is_none() || r.g.talk.as_ref().is_some_and(|t| t.text.starts_with(line)) {
            break;
        }
        if r.g.talk.is_some() {
            r.tap(Act::Interact)
        }
        r.step();
    }
    r.run(90);
    r
}

/// Reedmere on a morning after the gate was shut.
pub fn low_fen(season: u32, at: (i32, i32), hour: f32) -> Rig {
    let mut r = under();
    let w = &mut r.g.w;
    w.flags.extend(["fen_open", "fen_done", "fen_lit", "fen_low", "fen_seen", "sluice_shut", "sluice_open"].map(String::from));
    w.seen_events.extend(["sluice_cracks", "sluice_low", "fen_found"].map(String::from));
    w.mine = None;
    w.day = 112 + season * 28 + 9;
    w.min = hour * 60.0;
    w.weather = Weather::Sun;
    done(r.at(Fen, at.0, at.1, Dir::Down))
}
/// Reedmere being put back: two steps for every job that's finished, and one more with the builders in.
pub fn reedmere(step: usize, season: u32, at: (i32, i32), hour: f32) -> Rig {
    let mut r = low_fen(season, at, hour);
    mend(&mut r.g.w, step);
    r.settle();
    done(r.at(Fen, at.0, at.1, Dir::Down))
}
/// Ladder Hill in its sixth year, with so many of its rows planted and grown.
fn hill(season: u32, rows: usize, hour: f32) -> Rig {
    Rig::world(season, 17, hour).with(|w| {
        w.day += 112 * 5;
        w.finish_hill(rows);
        for y in 4..6 {
            w.hill.wine.push(sim::hill::Vintage { year: y, bottles: 6, stars: (y > 4).then_some(1), waiting: false })
        }
    })
}
/// The notice by the pump, half paid for.
fn reed_plans(id: &str, step: usize) -> Rig {
    let mut r = reedmere(step, 0, (52, 22), 10.0);
    let s = sim::works::site(id).unwrap();
    let given = s.needs.iter().map(|n| n.1 / 2).chain([0]).collect();
    r.g.w.works.insert(id.into(), sim::works::Work { given, ..Default::default() });
    r.open(Menu::Of(Ui::Works(id.into())));
    r
}
fn mend(w: &mut sim::world::World, step: usize) {
    w.flags.extend(["reed_dry", "reed_begun"].map(String::from));
    for (i, s) in sim::reed::REED.iter().enumerate().take(step.div_ceil(2)) {
        let over = i * 2 + 2 <= step;
        let given = s.needs.iter().map(|n| n.1).chain([s.gold]).collect();
        w.works.insert(s.id.into(), sim::works::Work { given, ready: (!over).then_some(w.day + 9), helped: None, done: over });
        if over {
            w.flags.insert(format!("built_{}", s.id));
            w.seen_events.insert(format!("built_{}", s.id));
        }
    }
    w.reed = step as u8;
    w.place_npcs_for_day();
}
/// Down in the drains, with the water at a height, and standing wherever it's wanted.
pub fn drains(level: u32, at: (i32, i32), flags: &[&str]) -> Rig {
    let mut r = under();
    let w = &mut r.g.w;
    w.flags.extend(["sluice_open", "sluice_seen", "fighting"].map(String::from));
    w.flags.extend(flags.iter().map(|f| f.to_string()));
    w.stats.insert("sluice_mark".into(), level);
    w.enter_drains();
    (w.p.x, w.p.y) = (at.0 as f32 * 16.0 + 8.0, at.1 as f32 * 16.0 + 11.0);
    w.p.safe = 1e6;
    r.run(75);
    r
}
/// The Bellkeeper in the middle of something.
pub fn eel(state: u8, what: u8, part: f32) -> Rig {
    let mut r = drains(1, (45, 14), &["sluice_grate"]);
    for _ in 0..1500 {
        r.step();
        r.g.w.p.safe = 1e6;
        let m = &r.g.w.mine.as_ref().unwrap().mons;
        if m.iter().any(|m| m.k().id == "eel" && m.state == state && m.what == what && m.part() >= part) {
            break;
        }
    }
    r
}
/// Down the stair with Torsten, and the thing already awake.
pub fn under() -> Rig {
    let mut r = hunted(8);
    let w = &mut r.g.w;
    w.p.xp[sim::data::S_COMBAT] = 3300;
    w.p.inv[3] = Some(Stack::new(it("keepers_glaive"), 1));
    w.p.worn = ["silver_helm", "silver_mail", "silver_boots"].map(|i| Some(it(i)));
    w.seen_events.insert("hunter_down".into());
    w.min = 20.5 * 60.0;
    w.p.map = Listening;
    w.interact(sim::hunter::STAIR);
    r.run(150);
    r.g.w.p.health = r.g.w.p.max_health;
    r
}
/// The fight itself, with her in the middle of something and so far gone in temper.
fn bout(what: u8, state: u8, part: f32, left: i32) -> Rig {
    let mut r = under();
    let w = &mut r.g.w;
    (w.p.x, w.p.y) = (15.5 * 16.0, 14.0 * 16.0);
    let m = &mut w.mine.as_mut().unwrap().mons[0];
    let len = if what == sim::mine::strzyga::SCREAM { 2.0 } else { 0.8 };
    (m.what, m.state, m.t, m.len) = (what, state, len * (1.0 - part), len);
    (m.hp, m.mood, m.held) = (m.max * left / 100, 2, m.max * left / 100);
    (m.x, m.y, m.vx, m.vy) = (15.5 * 16.0, 10.5 * 16.0, 0.0, 120.0);
    r.run(if what == sim::mine::strzyga::SCREAM { 70 } else { 8 });
    r
}
/// The last fight, stopped at the moment asked for.
fn duel(when: fn(&sim::event::Scene) -> bool) -> Rig {
    let mut r = under();
    if let Some(m) = &mut r.g.w.mine {
        m.mons.clear()
    }
    r.g.w.start_event("unsaid_end");
    for _ in 0..4000 {
        if r.g.w.scene.as_ref().is_none_or(when) {
            break;
        }
        if r.g.talk.is_some() {
            r.tap(Act::Interact)
        }
        r.step()
    }
    r
}

/// The journal of somebody in the thick of things, open at a page and a line.
fn quests(page: usize, sel: usize) -> Rig {
    let mut r = Rig::world(1, 9, 11.0).at(Town, 57, 50, Dir::Down).with(lived_in);
    let w = &mut r.g.w;
    w.quests = ["act3", "vault", "work_bakery", "start_cook", "start_museum"].map(String::from).to_vec();
    w.quests_done.extend(["act1", "act2", "varley", "start_till", "errand_owl"].map(String::from));
    w.quests_done.remove("vault");
    w.errands.clear();
    for e in ["boat", "neil"] {
        w.errands.insert(e.into(), (0, 0));
    }
    w.errands.insert("testament".into(), (1, 0));
    w.quests_done.insert("errand_vault_key".into());
    w.rewards = vec!["act2".into(), "errand_owl".into()];
    w.follow = Some("errand_boat".into());
    for (k, n) in [("pumpkin", 1), ("wood", 18), ("gold_bar", 2)] {
        w.p.give(sim::world::Stack::new(sim::data::it(k), n));
    }
    w.ev.clear();
    r.settle();
    r.open(Menu::Bag(Tab::Journal));
    r.g.mem.sub = page;
    r.g.mem.sel = sel;
    r.run(3);
    r
}

/// The neighbours' page, some way into a few of their stories.
fn known(chapters: &[(&str, u32)], open: &str) -> Rig {
    let mut r = Rig::world(1, 9, 11.0).at(Town, 57, 50, Dir::Down).with(lived_in);
    for (who, n) in chapters {
        r.g.w.stats.insert(format!("tale_{}", sim::data::npc_ix(who).unwrap()), *n);
    }
    r.g.w.flags.extend(["vault_done", "varley_over", "varley_here"].map(String::from));
    r.settle();
    r.open(Menu::Bag(Tab::People));
    r.g.mem.sub = sim::data::npc_ix(open).unwrap() + 1;
    r.run(3);
    r
}

/// The finest house, with the sets in it: Meadow in the kitchen, Manor in the bedroom, Harbour and Fenland beyond.
pub fn suited_home(w: &mut World) {
    use sim::home::*;
    w.p.house = 2;
    w.finish_works(&[]);
    let set = |suite: u8, v: &[(&str, i32, i32, u8)]| -> Vec<Piece> {
        v.iter().map(|p| Piece { kind: p.0.into(), suite, x: p.1, y: p.2, turn: p.3 }).collect()
    };
    w.home.pieces = [
        set(
            1,
            &[
                ("rug", 4, 4, 0),
                ("calendar", 3, 1, 0),
                ("mirror", 8, 1, 0),
                ("plant", 1, 2, 3),
                ("armchair", 3, 4, 1),
                ("small", 5, 3, 1),
                ("sofa", 6, 3, 0),
                ("table", 10, 5, 1),
                ("chair", 9, 5, 1),
                ("chair", 9, 6, 1),
                ("chair", 12, 5, 2),
                ("chair", 12, 6, 2),
                ("dresser", 1, 7, 0),
                ("plant", 14, 9, 1),
                ("lamp", 1, 5, 0),
            ],
        ),
        set(
            3,
            &[
                ("rug", 19, 4, 0),
                ("bed", 17, 2, 0),
                ("nightstand", 19, 2, 0),
                ("wardrobe", 22, 2, 0),
                ("drawers", 24, 2, 0),
                ("picture", 18, 1, 3),
                ("sconce", 23, 1, 0),
                ("bookcase", 16, 2, 0),
                ("armchair", 23, 5, 2),
                ("plant", 24, 7, 4),
            ],
        ),
        set(
            2,
            &[
                ("rug", 28, 4, 0),
                ("sofa", 29, 3, 0),
                ("armchair", 27, 4, 1),
                ("small", 32, 4, 0),
                ("bookcase", 35, 2, 1),
                ("bookcase", 36, 2, 2),
                ("lamp", 27, 2, 0),
                ("clock", 31, 1, 0),
                ("picture", 27, 1, 0),
                ("hanging", 34, 1, 0),
                ("tank", 34, 6, 0),
                ("desk", 32, 2, 0),
                ("globe", 37, 7, 0),
            ],
        ),
        set(
            4,
            &[
                ("rug", 22, 12, 0),
                ("armchair", 22, 11, 1),
                ("armchair", 25, 11, 2),
                ("table", 29, 12, 0),
                ("chair", 28, 12, 1),
                ("chair", 28, 13, 1),
                ("chair", 31, 12, 2),
                ("chair", 31, 13, 2),
                ("dresser", 34, 10, 0),
                ("shelf", 28, 9, 2),
                ("hanging", 20, 9, 0),
                ("lamp", 17, 11, 0),
                ("piano", 18, 10, 0),
                ("plant", 36, 15, 1),
                ("cot", 17, 13, 1),
                ("gclock", 26, 10, 0),
                ("scope", 36, 12, 0),
                ("basket", 24, 14, 0),
            ],
        ),
    ]
    .concat();
    w.home.pieces.iter_mut().filter(|p| !p.def().suited).for_each(|p| p.suite = 0);
    w.home.fitted = 1;
    for (i, (p, f)) in [(3, 1), (6, 3), (5, 1), (9, 5)].into_iter().enumerate() {
        (w.home.decor[i].paper, w.home.decor[i].floor) = (p, f)
    }
    w.refit()
}
/// Something taken up at one tile and carried to another.
fn arranging(x: i32, y: i32, tx: i32, ty: i32) -> Rig {
    let mut r = Rig::world(0, 9, 11.0).at(FarmHouse, x, y, Dir::Down);
    r.settle();
    r.open(Menu::Of(Ui::Arrange));
    r.tap(Act::Up);
    r.tap(Act::Up);
    r.tap(Act::Interact);
    for _ in 0..(tx - x).abs() {
        r.tap(if tx > x { Act::Right } else { Act::Left })
    }
    for _ in 0..(ty - 3).abs() {
        r.tap(if ty > 3 { Act::Down } else { Act::Up })
    }
    r.run(20);
    r
}
fn cupboard(page: usize) -> Rig {
    let mut r = Rig::world(0, 9, 11.0).at(FarmHouse, 5, 6, Dir::Down).with(|w| {
        w.p.gold = 90000;
        for (k, s) in [("sofa", 1), ("lamp", 1), ("chair", 2), ("chair", 2), ("mirror", 0), ("globe", 0)] {
            w.buy_piece(sim::home::kind(k).unwrap(), s);
        }
        for (k, n) in [("paper", 3), ("paper", 7), ("paper", 4), ("floor", 3), ("floor", 5), ("fitted", 1)] {
            w.buy_look(k, n);
        }
    });
    r.settle();
    r.open(Menu::Of(Ui::Arrange));
    r.run(4);
    r.tap(Act::TabNext);
    for _ in 0..page {
        r.tap(Act::TabNext)
    }
    r.tap(Act::Down);
    r.run(20);
    r
}
fn workshop(page: usize, dial: usize) -> Rig {
    let mut r = Rig::world(0, 9, 11.0).at(Carpenter, 5, 6, Dir::Up).with(|w| w.p.gold = 5000);
    r.settle();
    r.open(Menu::Of(Ui::Build));
    for _ in 0..page {
        r.tap(Act::TabNext)
    }
    r.run(2);
    for _ in 0..dial {
        r.tap(Act::Right)
    }
    r.tap(Act::Down);
    r.run(20);
    r
}
