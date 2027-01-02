//! Playing the game the way people do: every step below goes in as key presses, clicks, taps,
//! sticks or gestures, and the outcome is read back from the world.
use crate::*;
use game::title::Page;
use sim::fishing::Phase;
use sim::map::MapId::*;

type Res = Result<(), String>;
macro_rules! want { ($c:expr, $($m:tt)*) => { if !$c { return Err(format!($($m)*)) } } }

fn spring() -> Rig {
    let mut r = Rig::world(0, 9, 10.0).at(Farm, 44, 23, Dir::Down);
    for y in 20..34 {
        for x in 38..52 {
            r.g.w.remove(Farm, x, y);
        }
    }
    r.settle();
    r
}
fn pick(r: &mut Rig, id: &str) {
    let i = r.g.w.p.inv.iter().position(|s| s.as_ref().is_some_and(|s| s.id.key() == id)).unwrap_or_else(|| panic!("no {id}"));
    if i < 12 {
        r.tap(Act::slot(i))
    }
}
fn swing(r: &mut Rig) {
    r.tap(Act::Use);
    for _ in 0..80 {
        if r.g.w.p.act.is_none() {
            break;
        }
        r.step()
    }
    r.run(6)
}
fn quiet(r: &mut Rig) {
    r.run(3);
    r.hear_out();
    r.g.later.clear();
    if r.g.menu.is_some() {
        r.g.menu = None
    }
    r.run(3)
}

/// Short plays with an ending to check: what should happen, and how to find out.
pub const ALL: &[(&str, fn() -> Res)] = &[
    ("mend the tea room and meet who moves in", || {
        use sim::works::*;
        let mut r = Rig::world(0, 9, 10.0).at(Town, 57, 48, Dir::Up);
        r.g.w.works.clear();
        r.g.w.flags.retain(|f| !f.starts_with("built_"));
        let wren = sim::data::npc_ix("wren").unwrap();
        for e in &DATA.events {
            if e.id != "works_begin" && e.id != "built_tearoom" {
                r.g.w.seen_events.insert(e.id.clone());
            }
        }
        r.g.w.seen_events.remove("works_begin");
        r.g.w.flags.insert("arrived".into());
        r.run(10);
        r.hear_out();
        quiet(&mut r);
        want!(r.g.w.flag("works_begun"), "nobody explained the empty houses");
        r.g.w.finish_works(&["tearoom", "school", "netloft", "museum", "harbour", "gablehouse", "bakery", "bandstand"]);
        r.g.w.works.insert("tearoom".into(), Work::default());
        want!(r.g.w.npc_hidden(wren), "Wren is here before the roof is");
        let s = site("tearoom").unwrap();
        for (i, (k, n)) in s.needs.iter().enumerate() {
            r.g.w.p.inv[14 + i] = Some(sim::Stack::new(it(k), *n))
        }
        r.g.w.p.gold = s.gold as i64 + 50;
        r = r.at(Town, s.sign.0, s.sign.1 + 1, Dir::Up);
        quiet(&mut r);
        r.tap(Act::Interact);
        r.run(5);
        want!(r.g.menu == Some(Menu::Of(Ui::Works("tearoom".into()))), "the notice didn't open: {:?}", r.g.menu);
        r.tap(Act::Interact);
        r.run(3);
        want!(r.g.w.stage("tearoom") == Stage::Raising && r.g.w.p.gold == 50, "handing things over did nothing");
        let before = r.g.w.works["tearoom"].ready;
        r.tap(Act::Interact);
        r.run(3);
        want!(r.g.w.works["tearoom"].ready < before, "lending a hand didn't help");
        r.tap(Act::Back);
        r.run(3);
        for _ in 0..s.days + 1 {
            if r.g.w.stage("tearoom") == Stage::Done {
                break;
            }
            r.g.w.end_day(false);
        }
        r.g.w.ev.clear();
        r.g.w.min = 660.0;
        r = r.at(Town, 50, 42, Dir::Up);
        r.run(10);
        r.hear_out();
        quiet(&mut r);
        want!(r.g.w.seen_events.contains("built_tearoom"), "Wren never said hello");
        want!(!r.g.w.npc_hidden(wren) && !r.g.w.shut(Tearoom), "the tea room is still shut");
        Ok(())
    }),
    ("Reedmere is put back, a house at a time", || {
        use sim::reed::*;
        use sim::works::*;
        let mut r = crate::scenes::low_fen(0, (50, 26), 11.0);
        r.g.w.seen_events.retain(|e| e != "reed_begins" && !e.starts_with("built_reed"));
        r.g.w.flags.insert("reed_dry".into());
        r = r.at(Fen, 50, 27, Dir::Up);
        r.g.w.check_events();
        r.hear_out();
        quiet(&mut r);
        want!(r.g.w.flag("reed_begun"), "nobody brought a chair");
        for s in &REED {
            for _ in 0..=REST {
                r.g.w.end_day(false)
            }
            want!(r.g.w.reed_work().map(|x| x.id) == Some(s.id), "no notice for {}", s.id);
            for (i, (k, n)) in s.needs.iter().enumerate() {
                r.g.w.p.inv[14 + i] = Some(sim::Stack::new(it(k), *n))
            }
            r.g.w.p.gold = s.gold as i64;
            r.g.w.min = 900.0;
            r.g.w.ev.clear();
            r = r.at(Fen, SIGN.0, SIGN.1 + 1, Dir::Up);
            quiet(&mut r);
            r.tap(Act::Interact);
            r.run(5);
            want!(r.g.menu == Some(Menu::Of(Ui::Works(s.id.into()))), "the notice didn't open: {:?}", r.g.menu);
            r.tap(Act::Interact);
            r.run(3);
            want!(r.g.w.stage(s.id) == Stage::Raising && r.g.w.p.gold == 0, "{}: handing things over did nothing", s.id);
            r.tap(Act::Back);
            r.run(3);
            for _ in 0..s.days + 1 {
                if r.g.w.stage(s.id) != Stage::Done {
                    r.g.w.end_day(false)
                }
            }
            r.g.w.ev.clear();
            r.g.w.min = 1140.0;
            r = r.at(Fen, 48, 27, Dir::Up);
            r.g.w.check_events();
            r.hear_out();
            quiet(&mut r);
            want!(r.g.w.seen_events.contains(&format!("built_{}", s.id)), "nobody came to look at {}", s.id);
        }
        for (k, to) in sim::map::fen::LIVED {
            let q = r.g.w.map(Fen).warps.iter().find(|q| q.to == to).map(|q| (q.x, q.y)).unwrap();
            r.g.w.min = 1000.0;
            r = r.at(Fen, q.0, q.1 + 1, Dir::Up);
            r.i.press(Act::Up);
            r.run(60);
            r.i.release(Act::Up);
            r.run(40);
            want!(r.g.w.p.map == to, "house {k} can't be gone into from {:?}", r.g.w.p.tile());
        }
        Ok(())
    }),
    ("new game with a keyboard", || {
        let mut r = Rig::new(1280, 720);
        r.run(30);
        want!(r.g.screen == Screen::Title(Page::Main), "should open on the title");
        r.tap(Act::Down); // hands on the keys
        for _ in 0..8 {
            if r.g.screen == Screen::Title(Page::Create) {
                break;
            }
            r.tap(Act::Up);
            r.tap(Act::Interact);
            if r.g.screen != Screen::Title(Page::Create) && r.g.screen != Screen::Title(Page::Main) {
                r.tap(Act::Back)
            }
        }
        want!(r.g.screen == Screen::Title(Page::Create), "couldn't reach the new game page: {:?}", r.g.screen);
        want!(r.g.typing(), "letters should be letters here");
        r.i.text = "Tess".into();
        r.step();
        r.i.text = "!".into();
        r.step();
        r.i.backspace = 1;
        r.step();
        want!(r.g.title.name == "Tess", "typed name came out as {:?}", r.g.title.name);
        // down to the row that asks, and across it
        let mut seen = std::collections::HashSet::new();
        for a in [Act::Down, Act::Down, Act::Down, Act::Right, Act::Right] {
            r.tap(a);
            seen.insert(r.g.title.avatar.gender);
        }
        want!(seen.len() == 3, "only got to these answers: {seen:?}");
        r.tap(Act::Left);
        want!(r.g.title.avatar.gender == 1, "left didn't go back one");
        // each of the two has a look to start from, and is found again as it was left
        want!(r.g.title.avatar == Avatar::preset(MAN), "not the man's own look: {:?}", r.g.title.avatar);
        r.g.title.avatar.hat = 3;
        r.tap(Act::Left);
        want!(r.g.title.avatar == Avatar::preset(WOMAN), "not the woman's own look: {:?}", r.g.title.avatar);
        r.tap(Act::Right);
        want!(r.g.title.avatar.hat == 3, "the man's hat is gone");
        r.g.title.avatar.hat = 0;
        r.tap(Act::Down);
        r.tap(Act::Right);
        want!(r.g.title.avatar.age == 1, "down and right didn't add ten years");
        for _ in 0..4 {
            r.tap(Act::Up)
        }
        r.tap(Act::Right);
        want!(r.g.title.dressing.page == 1, "right along the top didn't turn the page");
        // and every row on it answers, down to the way out
        let was = r.g.title.avatar.clone();
        for _ in 0..9 {
            r.tap(Act::Down);
            r.tap(Act::Right)
        }
        let now = r.g.title.avatar.clone();
        want!(
            now.hair != was.hair && now.haircol != was.haircol && now.eyes != was.eyes && now.eye != was.eye,
            "a row was missed: {now:?}"
        );
        want!(now.shape != was.shape && now.manner != was.manner, "a row was missed: {now:?}");
        want!(now.lens != was.lens && now.beard != was.beard && now.mark != was.mark, "a row was missed: {now:?}");
        r.tap(Act::Down);
        r.tap(Act::Left);
        want!(r.g.title.avatar == now && r.g.typing(), "the buttons below can't be reached");
        r.click_on("pg2");
        want!(r.g.title.dressing.page == 2, "the clothes didn't open");
        r.click_on("Hat>");
        want!(r.g.title.avatar.hat == 1, "no hat");
        let who = r.g.title.avatar.clone();
        r.click_on("go");
        r.run(30);
        want!(r.g.w.p.avatar == who && r.g.w.p.name == "Tess", "somebody else moved in: {:?}", r.g.w.p.avatar);
        // and again at home
        r.g.w.scene = None;
        r.g.talk = None;
        r.g.menu = None;
        r.g.w.p.map = FarmHouse;
        let (x, y) = r.g.w.map(FarmHouse).props.iter().find(|p| p.kind == "wardrobe").map(|p| (p.x, p.y)).unwrap();
        want!(r.g.w.hint((x, y)) == Some("Get Changed".into()), "the wardrobe says {:?}", r.g.w.hint((x, y)));
        r.open(Menu::Of(Ui::Wardrobe));
        r.click_on("Hat>");
        want!(r.g.w.p.avatar.hat == 2, "couldn't change hats");
        r.click_on("done");
        want!(r.g.menu.is_none(), "the wardrobe wouldn't shut");
        Ok(())
    }),
    ("long news can be read to the end", || {
        let mut r = spring();
        r.g.updates.able = true;
        r.g.updates.notes = (0..40).map(|n| format!("Line {n}.")).collect();
        r.g.updates.state = game::Update::Offered("9.0.0".into());
        r.open(Menu::Updates);
        let at = |r: &Rig| *r.g.focus.scroll.get(&art::draw::key("news", &[])).unwrap_or(&-1);
        want!(at(&r) == 0, "it opens at line {}", at(&r));
        for _ in 0..60 {
            r.tap(Act::Down)
        }
        let end = at(&r);
        want!(end > 20 && end < 40, "down stops at {end}");
        r.tap(Act::Up);
        want!(at(&r) == end - 1, "up goes to {}", at(&r));
        Ok(())
    }),
    ("grow a turnip, keyboard only", || {
        let mut r = spring();
        let t = (44, 24);
        pick(&mut r, "hoe");
        swing(&mut r);
        want!(r.g.w.soil.contains_key(&t), "hoe didn't till {t:?}");
        pick(&mut r, "turnip_seeds");
        swing(&mut r);
        want!(r.g.w.soil[&t].crop.is_some(), "seed not planted");
        for d in 0..12 {
            if r.g.w.soil.get(&t).and_then(|s| s.crop.as_ref()).is_some_and(|c| c.ripe()) {
                want!(d >= 3, "ripe too soon");
                break;
            }
            r = r.at(Farm, 44, 23, Dir::Down);
            r.settle();
            pick(&mut r, "can");
            swing(&mut r);
            want!(
                r.g.w.soil[&t].water || r.g.w.raining(),
                "day {d}: not watered; holding {:?}, energy {}, talk {:?} menu {:?} scene {:?} at {:?} soil {:?}",
                r.g.w.p.held(),
                r.g.w.p.stamina,
                r.g.talk,
                r.g.menu,
                r.g.w.scene.is_some(),
                r.g.w.p.tile(),
                r.g.w.soil.get(&t)
            );
            r.g.w.end_day(false);
            quiet(&mut r);
        }
        r = r.at(Farm, 44, 23, Dir::Down);
        r.settle();
        quiet(&mut r);
        let had = r.g.w.p.count(sim::data::it("turnip"));
        r.tap(Act::Interact);
        r.run(40);
        want!(r.g.w.p.count(sim::data::it("turnip")) > had, "nothing harvested");
        Ok(())
    }),
    ("work a row without letting go of the button", || {
        // one key for the work and one for the way: the field gets done at a walk
        for tier in [0, 1] {
            let mut r = spring();
            for k in ["hoe", "can"] {
                r.g.w.p.tiers.insert(k.into(), tier);
            }
            let row: Vec<_> = (41..49).map(|x| (x, 24)).collect();
            let mut took = vec![];
            for (job, act) in [("hoe", Act::Use), ("turnip_seeds", Act::Use), ("can", Act::Use), ("turnip", Act::Interact)] {
                r = r.at(Farm, 39, 24, Dir::Right);
                r.settle();
                if job != "turnip" {
                    pick(&mut r, job)
                }
                r.g.w.p.stamina = r.g.w.p.max_stamina;
                let done = |r: &Rig| {
                    let n = row.iter().filter_map(|t| r.g.w.soil.get(t));
                    match job {
                        "hoe" => n.count(),
                        "can" => n.filter(|s| s.water).count(),
                        "turnip" => n.filter(|s| s.crop.is_none()).count(),
                        _ => n.filter(|s| s.crop.is_some()).count(),
                    }
                };
                r.i.press(Act::Right);
                r.step();
                r.i.press(act);
                let mut n = 0;
                while done(&r) < row.len() && n < 900 {
                    r.step();
                    n += 1
                }
                r.i.release(act);
                r.i.release(Act::Right);
                r.run(40);
                took.push((job, n, done(&r)));
                if job == "can" {
                    for t in &row {
                        let c = r.g.w.soil.entry(*t).or_default().crop.get_or_insert(Crop {
                            item: it("turnip"),
                            stage: 0,
                            day: 0,
                            regrowing: false,
                            dead: false,
                        });
                        c.stage = c.def().stages.len() as u8
                    }
                }
            }
            // eight tiles are a second and a half on foot: tilling and watering take a swing each on top, the rest hardly slows you
            for ((job, n, did), most) in took.iter().zip([260, 110, 260, 160]) {
                want!(*did == row.len() && *n <= most, "tier {tier}, {job}: {did} of {} in {n} steps", row.len())
            }
            if std::env::var("TIMES").is_ok() {
                println!("tier {tier}: {took:?}")
            }
        }
        Ok(())
    }),
    ("leave in the middle of things and come back to them", || {
        let mut r = Rig::world(0, 9, 11.0).at(Town, 57, 48, Dir::Up);
        r.settle();
        r.g.w.start_event("varley_comes");
        for _ in 0..600 {
            r.step();
            if r.g.talk.is_some() {
                break;
            }
        }
        let line = r.g.talk.as_ref().map(|t| t.text.clone()).ok_or("nobody spoke")?;
        let (slot, day) = (r.g.slot, r.g.w.day);
        r.g.keep(false);
        r.g.w = game::title::backdrop();
        r.g.talk = None;
        want!(r.g.load(slot), "it wouldn't load");
        r.run(3);
        want!(r.g.w.day == day && r.g.talk.as_ref().is_some_and(|t| t.text == line), "it says {:?}", r.g.talk);
        // a letter still waiting to be read is still waiting
        r.g.w.scene = None;
        r.g.talk = None;
        r.g.later.push_back(Menu::Note("Dear Robin".into()));
        r.g.keep(false);
        want!(r.g.load(slot), "it wouldn't load again");
        r.run(3);
        want!(r.g.menu == Some(Menu::Note("Dear Robin".into())), "the letter is gone: {:?}", r.g.menu);
        Ok(())
    }),
    ("till where the mouse points", || {
        let mut r = spring();
        pick(&mut r, "hoe");
        r.aim(45, 24);
        r.click();
        r.run(60);
        want!(
            r.g.w.soil.contains_key(&(45, 24)),
            "diagonal click should till that tile, got {:?}",
            r.g.w.soil.keys().collect::<Vec<_>>()
        );
        Ok(())
    }),
    ("till with a controller", || {
        let mut r = spring().device(Device::Xbox);
        r.i.stick = (1.0, 0.0);
        r.run(10);
        r.i.stick = (0.0, 0.0);
        r.run(5);
        want!(r.g.w.p.dir == Dir::Right, "stick should turn the farmer");
        let at = r.g.w.p.tile();
        swing(&mut r);
        want!(r.g.w.soil.contains_key(&(at.0 + 1, at.1)), "X should till ahead");
        Ok(())
    }),
    ("the mouse works the tile it points at, wherever you walk", || {
        let mut r = spring();
        // walking along on the keys with the button down, and the pointer on the row below
        r = r.at(Farm, 41, 24, Dir::Right);
        r.settle();
        pick(&mut r, "hoe");
        r.i.press(Act::Right);
        r.i.left_down = true;
        r.aim(42, 25);
        r.i.left_pressed = true;
        for _ in 0..200 {
            let x = r.g.w.p.tile().0;
            r.aim(x, 25);
        }
        r.i.release(Act::Right);
        r.i.left_down = false;
        r.run(30);
        let (below, ahead) = [25, 24].map(|y| r.g.w.soil.keys().filter(|t| t.1 == y).count()).into();
        want!(below >= 4 && ahead == 0, "{below} where it points, {ahead} ahead");
        // E is about what you face, though the pointer lies elsewhere
        r = r.at(Farm, 44, 30, Dir::Left);
        r.g.w.put(Farm, 43, 30, Obj::Twig);
        r.settle();
        r.aim(48, 30);
        r.tap(Act::Interact);
        want!(r.g.w.p.dir == Dir::Left, "E turned the farmer to {:?}", r.g.w.p.dir);
        Ok(())
    }),
    ("a click a little too far away walks there first", || {
        let mut r = spring();
        r = r.at(Farm, 42, 24, Dir::Down);
        r.settle();
        pick(&mut r, "hoe");
        r.aim(47, 24);
        r.click();
        r.run(150);
        want!(r.g.w.soil.keys().copied().collect::<Vec<_>>() == [(47, 24)], "tilled {:?}", r.g.w.soil.keys());
        want!(r.g.w.p.tile().0 < 47, "went further than needed");
        // the button stays down and the pointer moves on: the farmer keeps up with it
        r.i.left_pressed = true;
        r.i.left_down = true;
        for x in 0..6 {
            for _ in 0..60 {
                r.aim(48 - x, 26);
            }
        }
        r.i.left_down = false;
        r.run(60);
        let n = r.g.w.soil.keys().filter(|t| t.1 == 26).count();
        want!(n == 6, "{n} of 6");
        // somebody to talk to, five tiles off
        r = r.at(Farm, 42, 24, Dir::Down);
        let i = r.meet("mina");
        (r.g.w.npcs[i].x, r.g.w.npcs[i].y) = (47.0 * 16.0 + 8.0, 24.0 * 16.0 + 12.0);
        r.settle();
        r.aim(47, 24);
        r.i.right_pressed = true;
        r.run(150);
        want!(r.g.talk.is_some(), "nobody was talked to");
        r.settle();
        // the keys call it off
        r = r.at(Farm, 42, 28, Dir::Down);
        r.settle();
        r.aim(48, 28);
        r.click();
        r.hold(Act::Left, 6);
        r.run(120);
        want!(!r.g.w.soil.contains_key(&(48, 28)), "it went on regardless");
        Ok(())
    }),
    ("click to walk", || {
        let mut r = spring();
        r.g.settings.click_walk = true;
        r.i.device = Device::Touchpad;
        r.aim(49, 27);
        r.click();
        r.run(300);
        let t = r.g.w.p.tile();
        want!((t.0 - 49).abs() <= 1 && (t.1 - 27).abs() <= 1, "ended at {t:?}");
        want!(r.g.w.soil.is_empty(), "walking shouldn't swing the hoe");
        Ok(())
    }),
    ("the trackpad hint is the tap that works", || {
        let mut r = Rig::world(0, 9, 11.0).at(Farm, 33, 20, Dir::Up);
        r.i.device = Device::Touchpad;
        r.g.w.p.water = 5;
        r.settle();
        r.aim(33, 19);
        r.run(5);
        want!(r.g.w.hint((33, 19)).as_deref() == Some("Fill the Can"), "no well there");
        want!(r.g.shown == Some("tap"), "shows {:?}", r.g.shown);
        r.click();
        r.run(10);
        want!(r.g.w.p.water == r.g.w.can_holds(), "one tap left {} in it", r.g.w.p.water);
        // a tree under an axe: one tap would chop
        r.g.w.put(Farm, 33, 21, Obj::Tree { kind: 0, stage: 4, hp: 40, fruit: 0, age: 40 });
        r.aim(33, 21);
        r.run(5);
        want!(r.g.shown == Some("tap2"), "for a tree it shows {:?}", r.g.shown);
        Ok(())
    }),
    ("walls stop you", || {
        let mut r = Rig::world(0, 9, 10.0).at(FarmHouse, 5, 6, Dir::Up);
        r.settle();
        for a in [Act::Up, Act::Left, Act::Right] {
            r.hold(a, 240);
            let p = &r.g.w.p;
            want!(p.map != FarmHouse || !r.g.w.box_blocked(p.map, p.x, p.y, false), "stuck in a wall going {a:?}")
        }
        Ok(())
    }),
    ("walk out of the front door", || {
        let mut r = Rig::world(0, 9, 10.0).at(FarmHouse, 5, 6, Dir::Down);
        r.settle();
        let id = r.g.view.ground_id;
        let door = r.g.w.map(FarmHouse).warps[0].clone();
        r.put(door.x, door.y - 1, Dir::Down);
        r.hold(Act::Down, 60);
        want!(r.g.w.p.map == Farm, "still in {:?}", r.g.w.p.map);
        want!(r.g.view.ground_id != id, "the ground picture didn't change");
        Ok(())
    }),
    ("maps next door are ready before you get there", || {
        let mut r = Rig::world(3, 9, 10.0).at(Town, 57, 47, Dir::Down);
        r.g.view.ahead = true;
        let same = |r: &Rig, m: MapId| r.g.view.ground.px == art::terrain::bake(&r.g.w.ground(m), r.g.w.season()).px;
        // a busy machine may take a while over it
        for _ in 0..1200 {
            if r.g.view.ready(&r.g.w, Farm) {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(25));
            r.run(1)
        }
        want!(r.g.view.ready(&r.g.w, Farm), "the farm wasn't drawn ahead of time");
        r.g.w.warp(Farm, 47, 23);
        r.run(1);
        want!(same(&r, Farm), "the farm drawn ahead isn't the farm");
        // a path taken up elsewhere, or a new season, must not bring back an old drawing
        r.g.w.warp(Town, 57, 47);
        r.run(1);
        want!(same(&r, Town), "the town kept isn't the town");
        let path = (0..90).flat_map(|x| (0..60).map(move |y| (x, y))).find(|t| r.g.w.path_at(t.0, t.1)).ok_or("no path")?;
        r.g.w.lifted.insert(path);
        r.g.w.warp(Farm, 47, 23);
        r.run(1);
        want!(same(&r, Farm), "the farm still shows a path that was taken up");
        r.g.w.warp(Town, 57, 47);
        r.run(1);
        r.g.w.day += 28;
        r.g.w.warp(Farm, 47, 23);
        r.run(1);
        want!(same(&r, Farm), "the farm shows last season's ground");
        // and the night that the water went down
        r.g.w.warp(Fen, 15, 5);
        r.run(1);
        r.g.w.warp(Town, 57, 47);
        r.run(1);
        r.g.w.flags.insert("fen_low".into());
        r.g.w.warp(Fen, 15, 5);
        r.run(1);
        want!(same(&r, Fen), "Reedmere is still under water");
        Ok(())
    }),
    ("a new game never keeps the old ground", || {
        let mut r = Rig::new(1280, 720);
        r.run(5);
        let id = r.g.view.ground_id;
        r.g.start(World::new(3, "A", "B", Avatar::default()), 0);
        r.run(3);
        want!(r.g.view.ground_id != id, "ground {id} reused, so the renderer would show the title's grass");
        Ok(())
    }),
    ("chop a tree", || {
        let mut r = spring();
        let trees: Vec<_> = r.g.w.objs[&Farm].iter().filter(|(_, o)| matches!(o, Obj::Tree { .. })).map(|(k, _)| *k).collect();
        let t = trees.into_iter().find(|t| !r.g.w.tile_blocked(Farm, t.0 - 1, t.1, false)).ok_or("no reachable tree")?;
        r.put(t.0 - 1, t.1, Dir::Right);
        pick(&mut r, "axe");
        let had = r.g.w.p.count(sim::data::it("wood"));
        for _ in 0..25 {
            swing(&mut r);
            if r.g.w.p.stamina < 20.0 {
                r.g.w.p.stamina = 100.0
            }
        }
        want!(r.g.w.p.count(sim::data::it("wood")) > had, "no wood after 25 swings at {t:?}");
        Ok(())
    }),
    ("pinch zooms", || {
        let mut r = spring();
        r.i.screen = (2560, 1440);
        r.run(2);
        let s = r.g.scale;
        r.i.pinch = 0.4;
        r.step();
        r.step();
        want!(r.g.scale == s + 1, "scale {} -> {}", s, r.g.scale);
        r.i.pinch = f32::MIN_POSITIVE;
        r.step();
        Ok(())
    }),
    ("the interface has a size of its own", || {
        let mut r = spring();
        r.i.screen = (3840, 2160);
        r.run(2);
        want!((r.g.scale, r.g.ui_scale) == (6, 6), "4K starts at {} and {}", r.g.scale, r.g.ui_scale);
        for (zoom, ui) in [(0, -3), (2, -2), (-2, 3)] {
            (r.g.settings.zoom, r.g.settings.ui) = (zoom, ui);
            r.g.menu = None;
            r.run(40);
            // the pointer still finds the tile, and the button
            let p = r.g.w.p.tile();
            let (x, y) = (p.0 + 2, p.1 + 1);
            let at = r.g.view.world_to_screen(&r.g.frame, x as f32 * 16.0 + 8.0, y as f32 * 16.0 + 8.0);
            let s = r.g.scale as f32;
            let back = r.g.view.screen_to_world(&r.g.frame, at.0, at.1);
            want!((back.0 / 16.0) as i32 == x && (back.1 / 16.0) as i32 == y, "{zoom} {ui}: {back:?} isn't on {x},{y}");
            want!(at.0 as f32 * s < 3840.0 && at.1 as f32 * s < 2160.0, "{zoom} {ui}: off the screen");
            r.open(Menu::Bag(Tab::System));
            r.click_on("Controls");
            r.run(4);
            want!(r.g.menu == Some(Menu::Controls), "{zoom} {ui}: the button wasn't under the pointer, {:?}", r.g.menu);
        }
        Ok(())
    }),
    ("two-finger scroll turns the hotbar", || {
        let mut r = spring();
        r.i.device = Device::Touchpad;
        r.i.scroll = 1.0;
        r.step();
        want!(r.g.w.p.sel == 1, "slot {}", r.g.w.p.sel);
        for _ in 0..4 {
            r.i.scroll = 0.25;
            r.step()
        }
        want!(r.g.w.p.sel == 2, "small movements should add up, slot {}", r.g.w.p.sel);
        r.i.scroll = -3.0;
        r.step();
        want!(r.g.w.p.sel == 11, "should wrap, slot {}", r.g.w.p.sel);
        Ok(())
    }),
    ("every menu page opens with a pad", || {
        let mut r = Rig::world(1, 9, 11.0).at(Farm, 47, 23, Dir::Down).with(lived_in).device(Device::Deck);
        r.settle();
        r.tap(Act::Menu);
        let mut seen = vec![];
        for _ in 0..8 {
            let Some(Menu::Bag(t)) = r.g.menu.clone() else {
                return Err(format!(
                    "bag closed after {seen:?}, menu {:?} screen {:?} scene {}",
                    r.g.menu,
                    r.g.screen,
                    r.g.w.scene.is_some()
                ));
            };
            if !seen.contains(&t) {
                seen.push(t)
            }
            for a in [Act::Down, Act::Right, Act::Down, Act::Up] {
                r.tap(a)
            }
            r.tap(Act::TabNext)
        }
        want!(seen.len() == 8, "only saw {seen:?}");
        r.tap(Act::Back);
        want!(r.g.menu.is_none(), "Back should close the bag");
        Ok(())
    }),
    ("buy seeds with a pad", || {
        let mut r = Rig::world(0, 9, 11.0).at(Store, 6, 17, Dir::Up).device(Device::Xbox);
        r.settle();
        r.open(Menu::Of(Ui::Shop("store".into())));
        let g = r.g.w.p.gold;
        for _ in 0..12 {
            r.tap(Act::Interact);
            if r.g.w.p.gold < g {
                return Ok(());
            }
            r.tap(Act::Down)
        }
        Err("gold never went down".into())
    }),
    ("move things about the bag with a mouse", || {
        let mut r = spring();
        r.open(Menu::Bag(Tab::Items));
        let q =
            r.g.frame
                .ui
                .iter()
                .filter(|q| q.w == 20 && q.h == 20)
                .map(|q| (q.x as i32, q.y as i32, q.w as i32))
                .collect::<Vec<_>>();
        let q: Vec<_> = q.iter().filter(|a| q.iter().filter(|b| b.1 == a.1).count() >= 12).cloned().collect();
        want!(q.len() >= 36, "expected a grid of slots, found {}", q.len());
        let mut rows: Vec<_> = q.clone();
        rows.sort_by_key(|q| (q.1, q.0));
        rows.dedup();
        let s = r.g.ui_scale as f32;
        let (a, b) = (rows[0], *rows.iter().find(|x| x.1 > rows[0].1 + 30).ok_or("one row only")?);
        let first = r.g.w.p.inv[0].clone();
        for c in [a, b] {
            r.point((c.0 + c.2 / 2) as f32 * s, (c.1 + c.2 / 2) as f32 * s);
            r.click()
        }
        want!(r.g.w.p.inv[0] != first, "the first slot still holds the hoe; clicked {a:?} then {b:?}, row {:?}", &rows[..3]);
        want!(r.g.w.p.inv.iter().flatten().any(|s| Some(s) == first.as_ref()), "the hoe was lost");
        Ok(())
    }),
    ("give a present", || {
        let mut r = Rig::world(0, 9, 11.0).at(Town, 60, 45, Dir::Down);
        r.settle();
        let i = r.meet("mina");
        let love = DATA.npcs[i].loves[0];
        let love =
            DATA.items.iter().find(|d| format!("{love:?}").contains(&d.id)).map(|d| d.id.clone()).unwrap_or("strawberry".into());
        r.g.w.p.inv[0] = Some(Stack::new(sim::data::it(&love), 1));
        r.g.w.p.sel = 0;
        let p = r.g.w.npcs[i].points;
        r.tap(Act::Use);
        r.run(30);
        quiet(&mut r);
        want!(r.g.w.npcs[i].points > p, "friendship didn't rise ({love})");
        want!(r.g.w.p.inv[0].is_none(), "the present is still in the bag");
        Ok(())
    }),
    ("catch a fish", || {
        for try_ in 0..6 {
            let mut r = Rig::world(1, 9, 10.0).at(Beach, 33, 35, Dir::Down).with(|w| {
                w.p.sel = 6;
                w.rng = sim::rng::Rng::new(90 + try_)
            });
            r.settle();
            r.hold(Act::Use, 40);
            let had: u32 = r.g.w.p.inv.iter().flatten().map(|s| s.n).sum();
            for _ in 0..5000 {
                match r.g.w.fishing.as_ref().map(|f| f.phase) {
                    None => break,
                    Some(Phase::Bite) => r.tap(Act::Use),
                    Some(Phase::Reel) => {
                        let f = r.g.w.fishing.as_ref().unwrap();
                        if f.ease() {
                            r.i.release(Act::Use)
                        } else {
                            r.i.press(Act::Use)
                        }
                        r.step()
                    }
                    _ => r.step(),
                }
            }
            r.i.release(Act::Use);
            r.run(60);
            if r.g.w.p.inv.iter().flatten().map(|s| s.n).sum::<u32>() > had {
                return Ok(());
            }
        }
        Err("six casts, nothing landed".into())
    }),
    ("fight in the mine", || {
        let mut r = Rig::world(0, 9, 10.0);
        r.g.w.enter_floor(4);
        r.g.w.p.tiers.insert("sword".into(), 3);
        r.run(20);
        pick(&mut r, "sword");
        want!(r.g.w.mine.as_ref().is_some_and(|m| !m.mons.is_empty()), "floor 4 should have monsters");
        let (x, y) = {
            let m = &r.g.w.mine.as_ref().unwrap().mons[0];
            (m.x, m.y)
        };
        r.g.w.p.x = x - 14.0;
        r.g.w.p.y = y;
        r.g.w.p.dir = Dir::Right;
        r.g.w.p.max_health = 900.0;
        r.g.w.p.health = 900.0;
        for _ in 0..40 {
            let Some(m) = r.g.w.mine.as_ref().and_then(|m| m.mons.first()) else { return Ok(()) };
            if m.dead {
                return Ok(());
            }
            let (dx, dy) = (m.x - r.g.w.p.x, m.y - r.g.w.p.y);
            r.g.w.p.dir = Dir::of(dx, dy);
            swing(&mut r);
            if let Some(m) = r.g.w.mine.as_ref().and_then(|m| m.mons.first()) {
                let (mx, my) = (m.x, m.y);
                let d = ((mx - r.g.w.p.x).powi(2) + (my - r.g.w.p.y).powi(2)).sqrt();
                if d > 20.0 {
                    r.g.w.p.x = mx - 14.0;
                    r.g.w.p.y = my
                }
            }
        }
        Err("forty swings and it still stands".into())
    }),
    ("save, quit to title, carry on", || {
        let mut r = Rig::world(1, 9, 11.0).at(Farm, 47, 23, Dir::Down).with(lived_in);
        r.settle();
        r.g.slot = 1;
        r.g.save();
        let (g, d, n) = (r.g.w.p.gold, r.g.w.day, r.g.w.soil.len());
        r.g.w.p.gold = 1;
        want!(r.g.load(1), "save didn't load");
        r.run(10);
        want!((r.g.w.p.gold, r.g.w.day, r.g.w.soil.len()) == (g, d, n), "came back different");
        Ok(())
    }),
    ("a new game begins in the city and ends up on the farm", || {
        // whatever you answer, and even if you leave halfway and come back
        for answer in 0..3 {
            let mut r = Rig::new(1280, 720);
            r.g.start(World::new(5, "Robin", "Wickfield", Avatar::default()), 0);
            let (mut seen, mut left) = (vec![], false);
            for _ in 0..20000 {
                r.step();
                if r.g.w.scene.is_none() {
                    break;
                }
                let Some(l) = r.g.w.scene.as_ref().and_then(|s| s.line.clone()) else { continue };
                if !left && l.text.contains("umbrellas today") {
                    left = true;
                    r.g.w = World::load(&r.g.w.save()?)?;
                    r.g.talk = None;
                    want!(r.g.w.p.map == LostOffice, "it comes back to {:?}", r.g.w.p.map);
                    continue;
                }
                seen.push(l.text);
                r.g.w.scene_advance(if l.choices.is_empty() { usize::MAX } else { answer });
                r.g.talk = None
            }
            want!(r.g.w.scene.is_none() && r.g.w.flag("arrived"), "it never ends, after {:?}", seen.last());
            want!(r.g.w.p.map == Farm && r.g.w.day == 0 && r.g.w.hour() < 7.0, "{:?} at {}", r.g.w.p.map, r.g.w.clock());
            want!(left && seen.iter().any(|t| t.contains("Claimed")), "something was left out");
        }
        Ok(())
    }),
    ("a fourth farm never takes the place of another", || {
        let mut r = Rig::new(1280, 720);
        let w = Rig::world(0, 9, 10.0).g.w.save()?;
        for i in 0..3 {
            // one of them can't be read: that is no reason to write over it
            r.g.store.write(&format!("save{i}"), if i == 1 { "rubbish" } else { &w })?
        }
        r.g.title.refresh(r.g.store.as_ref());
        r.run(30);
        r.click_on("new");
        r.run(5);
        want!(r.g.screen == Screen::Title(Page::Load), "it goes to {:?}", r.g.screen);
        want!(!r.g.toasts.is_empty(), "and doesn't say why");
        want!(r.g.store.read("save1").as_deref() == Some("rubbish"), "the second is gone");
        Ok(())
    }),
    ("any scene can be watched from the title, and nothing is saved", || {
        let mut r = Rig::new(1280, 720);
        r.run(30);
        r.click_on("scenes");
        r.run(5);
        want!(r.g.screen == Screen::Title(Page::Scenes), "it goes to {:?}", r.g.screen);
        r.g.watch("sable_2");
        r.run(60);
        want!(r.g.w.scene.is_some(), "nothing is on");
        for _ in 0..4000 {
            if r.g.screen != Screen::Play {
                break;
            }
            if r.g.talk.as_ref().is_some_and(|t| !t.choices.is_empty()) {
                // the mouse was last, so the first press of a key only shows where you are
                r.tap(Act::Down)
            }
            if r.g.talk.is_some() {
                r.tap(Act::Interact)
            }
            r.step()
        }
        want!(
            r.g.screen == Screen::Title(Page::Scenes),
            "it doesn't come back to the list: {:?}, {:?}",
            r.g.w.scene.as_ref().map(|s| (&s.id, s.pc, s.wait)),
            r.g.talk.as_ref().map(|t| &t.text)
        );
        r.g.watch("the_flood");
        r.run(60);
        r.tap(Act::Back);
        r.run(5);
        want!(r.g.screen == Screen::Title(Page::Scenes), "there's no way out");
        want!((0..3).all(|i| r.g.store.read(&format!("save{i}")).is_none()), "it saved something");
        Ok(())
    }),
    ("the mine can be practised from the title, and nothing is saved", || {
        let mut r = Rig::new(1280, 720);
        r.run(30);
        r.click_on("drill");
        r.run(5);
        want!(r.g.screen == Screen::Title(Page::Drill), "it goes to {:?}", r.g.screen);
        for k in 0..sim::drill::DRILLS.len() {
            r.g.drill(k, k % 2);
            r.run(40);
            want!(r.g.screen == Screen::Play && r.g.w.p.map == sim::MapId::Mine, "{} doesn't start", sim::drill::DRILLS[k].0);
            r.g.keep(false)
        }
        // knocked out, or up the ladder, it goes back to the list
        r.g.w.p.health = 0.0;
        for _ in 0..600 {
            if r.g.screen != Screen::Play {
                break;
            }
            r.step()
        }
        want!(r.g.screen == Screen::Title(Page::Drill), "there's no way out");
        want!((0..3).all(|i| r.g.store.read(&format!("save{i}")).is_none()), "it saved something");
        Ok(())
    }),
    ("a damaged save falls back to the start of the day", || {
        let dir = std::env::temp_dir().join(format!("wickmere-test-{}", std::process::id()));
        let mut r = Rig::world(0, 9, 10.0).at(Farm, 44, 23, Dir::Down);
        r.g.store = Box::new(DirStore(dir.clone()));
        r.g.w.end_day(false);
        r.run(5);
        let (slot, day, gold) = (r.g.slot, r.g.w.day, r.g.w.p.gold);
        // later that day, and then something goes wrong with the file
        r.g.w.p.gold += 77;
        r.g.keep(false);
        want!(r.g.load(slot) && r.g.w.p.gold == gold + 77, "the later save isn't the one that loads");
        let file = dir.join(format!("save{slot}.ron"));
        let whole = std::fs::read_to_string(&file).map_err(|e| e.to_string())?;
        std::fs::write(&file, &whole[..whole.len() / 3]).map_err(|e| e.to_string())?;
        want!(r.g.load(slot), "nothing loads");
        want!(r.g.w.p.gold == gold && r.g.w.day == day, "day {} with {}g", r.g.w.day, r.g.w.p.gold);
        let _ = std::fs::remove_dir_all(dir);
        Ok(())
    }),
    ("a neighbour comes to supper, and goes home", || {
        let mut r = Rig::world(2, 9, 17.0);
        let bram = sim::data::npc_ix("bram").unwrap();
        r.g.w.stats.insert("supper_guest".into(), bram as u32);
        r.g.w.stats.insert("supper_day".into(), r.g.w.day + 1);
        r.g.w.p.inv.iter_mut().for_each(|s| *s = None);
        r.g.w.p.inv[9] = Some(Stack::new(it("pumpkin_soup"), 1));
        let mut r = r.at(FarmHouse, 8, 7, Dir::Down);
        r.run(20);
        want!(r.g.w.scene.is_none(), "they came an hour early");
        r.g.w.min = 1085.0;
        let liked = r.g.w.npcs[bram].points;
        r.run(20);
        want!(r.g.w.scene.is_some(), "nobody came");
        for _ in 0..6000 {
            if r.g.w.scene.is_none() && r.g.talk.is_none() {
                break;
            }
            r.tap(Act::Interact)
        }
        want!(r.g.w.scene.is_none(), "supper never ends");
        want!(r.g.w.npcs[bram].points > liked && r.g.w.p.count(it("pumpkin_soup")) == 0, "nobody ate anything");
        let (x, y) = (r.g.w.p.x, r.g.w.p.y);
        r.hold(Act::Down, 20);
        want!((r.g.w.p.x, r.g.w.p.y) != (x, y), "stuck after supper");
        Ok(())
    }),
    ("a building goes where you put it", || {
        use sim::farm::design;
        let bare = |w: &mut World| {
            w.renown = 100_000;
            w.p.gold = 50_000;
            if let Some(o) = w.objs.get_mut(&Farm) {
                o.retain(|t, _| !(44..75).contains(&t.0) || !(28..45).contains(&t.1))
            }
            for (k, n) in design("workshed").unwrap().needs {
                w.give(sim::Stack::new(it(k), *n));
            }
            w.p.sel = 11;
        };
        for d in [Device::Keys, Device::Deck] {
            let mut r = Rig::world(0, 9, 11.0).at(Farm, 54, 38, Dir::Up).with(bare).device(d);
            r.settle();
            r.open(Menu::Of(Ui::Build));
            r.g.mem.sub = 4;
            r.run(5);
            r.tap(Act::Interact);
            want!(r.g.w.p.count(it("plan_workshed")) == 1, "{d:?}: no plan");
            r.tap(Act::Back);
            r.run(3);
            let at = r.g.w.p.inv.iter().position(|s| s.as_ref().is_some_and(|s| s.id.key() == "plan_workshed")).unwrap();
            r.g.w.p.inv.swap(0, at);
            r.g.w.p.sel = 0;
            r.run(3);
            let lay = r.g.view.lay.as_ref().map(|l| (l.at, l.ok));
            want!(lay == Some(((52, 34), Ok(()))), "{d:?}: shown at {lay:?}");
            r.tap(Act::Use);
            r.run(3);
            want!(r.g.w.plots["workshed"].at == Some((52, 34)) && r.g.view.lay.is_none(), "{d:?}: {:?}", r.g.w.plots);
        }
        // by mouse: where the pointer is, and not where you stand
        let mut r = Rig::world(0, 9, 11.0).at(Farm, 54, 38, Dir::Up).with(bare);
        r.settle();
        r.g.w.buy_plan(design("workshed").unwrap());
        let at = r.g.w.p.inv.iter().position(|s| s.as_ref().is_some_and(|s| s.id.key() == "plan_workshed")).unwrap();
        r.g.w.p.inv.swap(0, at);
        r.g.w.p.sel = 0;
        r.aim(61, 40);
        r.run(3);
        r.click();
        r.run(3);
        want!(r.g.w.plots["workshed"].at == Some((58, 38)), "the mouse put it at {:?}", r.g.w.plots["workshed"].at);
        want!(r.g.w.p.tile() == (54, 38), "and then you walked off");
        Ok(())
    }),
    ("furniture goes where you put it", || {
        let chair = |r: &Rig| r.g.w.home.pieces.iter().filter(|p| p.kind == "armchair").map(|p| (p.x, p.y)).collect::<Vec<_>>();
        let many = |r: &Rig| r.g.w.pieces_owned().values().sum::<u32>();
        // by hand: one armchair, a tile to the left and back down to the floor
        for d in [Device::Keys, Device::Deck] {
            let mut r = Rig::world(0, 9, 11.0).at(FarmHouse, 5, 7, Dir::Up).device(d);
            r.settle();
            r.open(Menu::Of(Ui::Arrange));
            let all = many(&r);
            for a in [Act::Up, Act::Up, Act::Up, Act::Up, Act::Left, Act::Left] {
                r.tap(a)
            }
            r.tap(Act::Interact);
            want!(chair(&r) == [(8, 3)], "{d:?}: the armchair wasn't taken up: {:?}", chair(&r));
            for a in [Act::Down, Act::Down, Act::Down, Act::Interact] {
                r.tap(a)
            }
            want!(chair(&r).contains(&(3, 6)), "{d:?}: the armchair is at {:?}", chair(&r));
            r.tap(Act::Back);
            r.run(2);
            want!(r.g.menu.is_none() && many(&r) == all, "{d:?}: {} pieces of {all}", many(&r));
        }
        // with the mouse: into the cupboard, by way of the button
        let mut r = Rig::world(0, 9, 11.0).at(FarmHouse, 5, 7, Dir::Up);
        r.settle();
        r.open(Menu::Of(Ui::Arrange));
        let all = many(&r);
        r.aim(8, 3);
        r.click();
        want!(chair(&r).len() == 1, "a click didn't take the armchair up");
        r.click_on("furn_away");
        want!(chair(&r).len() == 1 && many(&r) == all, "the armchair went nowhere: {} of {all}", many(&r));
        // and a game that is shut with something in hand still has it
        r.aim(3, 3);
        r.run(2);
        r.click();
        want!(chair(&r).is_empty(), "a click didn't take the other armchair up");
        r.g.keep(false);
        want!(chair(&r) == [(3, 3)] && many(&r) == all, "saving lost the armchair: {} of {all}", many(&r));
        Ok(())
    }),
    ("the day ends in bed", || {
        let mut r = Rig::world(0, 9, 22.0).at(FarmHouse, 5, 6, Dir::Up);
        r.settle();
        let d = r.g.w.day;
        r.open(Menu::Of(Ui::Sleep));
        for _ in 0..6 {
            r.tap(Act::Interact);
            if r.g.w.day > d {
                break;
            }
            r.tap(Act::Up)
        }
        want!(r.g.w.day == d + 1, "still day {}", r.g.w.day);
        r.run(5);
        want!(r.g.w.hour() < 7.0, "woke at {}", r.g.w.clock());
        Ok(())
    }),
    ("prompts match what you hold", || {
        let all = [Device::Keys, Device::Touchpad, Device::Xbox, Device::PlayStation, Device::Deck, Device::Nintendo];
        let v = all.map(|device| Input { device, ..Input::new(640, 360) }.icon(Act::Interact));
        want!(v == ["E", "tap2", "xa", "cross", "da", "da"], "{v:?}");
        // and how it is laid out
        let v = Layout::ALL.map(|layout| Input { device: Device::Xbox, layout, ..Input::new(640, 360) }.icon(Act::Jump));
        want!(v == ["xb", "RB", "xb", "dpad_left"], "{v:?}");
        // settings lead to the controls page, and back leads to settings again
        let mut r = Rig::world(0, 9, 11.0).at(FarmHouse, 5, 6, Dir::Down);
        r.settle();
        r.open(Menu::Controls);
        r.tap(Act::Back);
        r.run(3);
        want!(r.g.menu == Some(Menu::Bag(Tab::System)), "Back from the controls went to {:?}", r.g.menu);
        Ok(())
    }),
    ("a controller laid out as on a Switch", || {
        let (l, d) = (Layout::Valley, Device::Nintendo);
        let mut r = spring().device(d);
        r.g.settings.layout = 1;
        let mut h = Hands::default();
        let mut push = |r: &mut Rig, b: Btn| {
            h.button(b, true, l, d, &mut r.i);
            r.step();
            h.button(b, false, l, d, &mut r.i);
            r.run(3)
        };
        // B is the lower button there: it opens the bag, and puts it away again
        push(&mut r, Btn::South);
        want!(r.g.menu == Some(Menu::Bag(Tab::Items)), "B opened {:?}", r.g.menu);
        push(&mut r, Btn::RT);
        want!(r.g.menu.is_some() && r.g.menu != Some(Menu::Bag(Tab::Items)), "ZR should turn the tabs");
        push(&mut r, Btn::South);
        want!(r.g.menu.is_none(), "B should close the bag, not {:?}", r.g.menu);
        for (b, t) in [(Btn::North, Tab::Craft), (Btn::Select, Tab::Journal), (Btn::R3, Tab::Map), (Btn::Start, Tab::Items)] {
            push(&mut r, b);
            want!(r.g.menu == Some(Menu::Bag(t)), "{b:?} opened {:?}", r.g.menu);
            push(&mut r, b);
            want!(r.g.menu.is_none(), "{b:?} should close it again")
        }
        let was = r.g.w.p.sel;
        push(&mut r, Btn::RT);
        want!(r.g.w.p.sel == was + 1, "ZR should turn the hotbar");
        push(&mut r, Btn::LT);
        push(&mut r, Btn::RB);
        want!(r.g.w.p.z > 0.0, "R should jump");
        r.run(60);
        // the right stick points at a tile across a corner, and Y works it
        pick(&mut r, "hoe");
        let at = r.g.w.p.tile();
        r.i.point = (0.6, 0.6);
        for _ in 0..120 {
            r.step();
            let p = r.g.hand.expect("a pointer");
            let k = r.g.scale as f32;
            let t = r.g.view.screen_to_world(&r.g.frame, (p.0 / k) as i32, (p.1 / k) as i32);
            if t.0 > (at.0 as f32 + 1.4) * 16.0 && t.1 > (at.1 as f32 + 1.4) * 16.0 {
                break;
            }
        }
        r.i.point = (0.0, 0.0);
        r.run(90);
        push(&mut r, Btn::West);
        r.run(40);
        want!(r.g.w.soil.contains_key(&(at.0 + 1, at.1 + 1)), "tilled {:?} from {at:?}", r.g.w.soil.keys().collect::<Vec<_>>());
        r.i.stick = (-1.0, 0.0);
        r.run(5);
        want!(r.g.hand.is_none(), "walking on should put the pointer away");
        Ok(())
    }),
    ("the layout is chosen on the controls page", || {
        let mut r = Rig::world(0, 9, 11.0).at(FarmHouse, 5, 6, Dir::Down).device(Device::Xbox);
        r.settle();
        r.open(Menu::Controls);
        for want in [1, 2, 3, 0] {
            r.click_on("layout");
            r.run(2);
            want!(r.g.settings.layout == want, "layout {} instead of {want}", r.g.settings.layout);
        }
        // and without a pointer: down to it, and to the side
        r.tap(Act::Back);
        r.g.focus.mouse = false;
        r.open(Menu::Controls);
        r.run(2);
        r.tap(Act::Down);
        r.tap(Act::Right);
        want!(r.g.settings.layout == 1, "the stick left it at {}", r.g.settings.layout);
        Ok(())
    }),
    ("keys and mouse both work in a shop", || {
        let mut r = Rig::world(0, 9, 11.0).at(FarmHouse, 5, 6, Dir::Down).with(|w| w.p.gold = 9000);
        r.settle();
        r.open(Menu::Of(Ui::Shop("store".into())));
        let left = |r: &Rig| r.g.w.shop_stock("store")[0].1.max(1);
        let one = left(&r);
        // the keyboard alone
        r.tap(Act::Down);
        r.tap(Act::Up);
        r.tap(Act::Interact);
        want!(r.g.w.p.gold == 9000 - one, "E bought {}g worth", 9000 - r.g.w.p.gold);
        r.tap(Act::Alt);
        want!(r.g.w.p.gold == 9000 - one * 6, "X bought {}g worth", 9000 - r.g.w.p.gold);
        // a screen with a button of its own opens from another, and shuts again
        r.g.menu = None;
        r.open(Menu::Bag(Tab::Items));
        r.tap(Act::Map);
        want!(r.g.menu == Some(Menu::Bag(Tab::Map)), "M went to {:?}", r.g.menu);
        r.tap(Act::Map);
        r.run(3);
        want!(r.g.menu.is_none(), "M left {:?} open", r.g.menu);
        Ok(())
    }),
    ("the frame rate never wavers", || {
        for hz in [60.0, 90.0] {
            let mut r = Rig::world(1, 9, 11.0).at(Farm, 40, 26, Dir::Right).with(|w| {
                for (x, y) in (36..62).flat_map(|x| (23..29).map(move |y| (x, y))) {
                    w.remove(Farm, x, y);
                }
            });
            r.settle();
            (r.i.hz, r.i.dt) = (hz, 1.0 / hz);
            for _ in 0..600 {
                r.step();
                want!(r.g.steady && r.g.pace() == Pace::Fps(hz as u32), "standing still asked for {:?} at {hz} Hz", r.g.pace());
            }
            // and somebody walking gets as far in each picture as in the last
            r.i.press(Act::Right);
            r.run(60);
            let mut at = vec![];
            for _ in 0..60 {
                let was = r.g.view.cam.0;
                r.step();
                at.push(r.g.view.cam.0 - was)
            }
            let (lo, hi) = at.iter().fold((f32::MAX, f32::MIN), |(l, h), d| (l.min(*d), h.max(*d)));
            want!(lo > 0.2 && hi - lo < 0.25, "at {hz} Hz the view moved between {lo:.2} and {hi:.2} pixels a picture");
        }
        Ok(())
    }),
    ("nothing moves, nothing is redrawn", || {
        let mut r = Rig::world(0, 9, 11.0).at(FarmHouse, 5, 6, Dir::Down);
        r.settle();
        r.open(Menu::Bag(Tab::Skills));
        r.run(60);
        let (f, s) = (r.frames, r.still);
        r.i.dt = 1.0 / 6.0;
        r.run(60);
        let k = (r.still - s) as f32 / (r.frames - f) as f32;
        want!(k > 0.5, "only {:.0}% of idle menu frames were identical", k * 100.0);
        want!(matches!(r.g.pace(), Pace::Fps(n) if n <= 6), "an open menu asked for {:?}", r.g.pace());
        r.i.focused = false;
        r.run(2);
        want!(r.g.pace() == Pace::Idle, "in the background a menu should sleep, not {:?}", r.g.pace());
        Ok(())
    }),
];
