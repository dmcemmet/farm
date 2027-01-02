//! What the game costs to run. Plays scenes at the pace the game itself asks for and counts
//! how often the graphics card would really be woken.
use crate::*;
use std::time::Instant;

/// What some stretch of play costs to run.
pub struct Cost {
    pub name: &'static str,
    /// Updates a second, and how many of them changed the picture.
    pub updates: f32,
    pub shown: f32,
    /// Milliseconds for an update, on average.
    pub ms: f32,
    /// The longest of them, in milliseconds.
    pub worst: f32,
    pub quads: usize,
}
const SECS: f32 = 6.0;
/// Runs a rig for a while at whatever pace the game asks for, and times it.
fn measure(name: &'static str, mut r: Rig, mut each: impl FnMut(&mut Rig, f32)) -> Cost {
    r.run(60);
    let (mut t, mut n, mut last, mut shown) = (0.0, 0, 0, 0);
    let (mut busy, mut worst) = (0.0, 0.0f32);
    while t < SECS {
        let dt = match r.g.pace() {
            Pace::Fps(n) => 1.0 / n as f32,
            Pace::Idle => {
                t = SECS;
                break;
            }
        };
        t += dt;
        n += 1;
        r.i.dt = dt;
        each(&mut r, t);
        let a = Instant::now();
        r.step();
        let took = a.elapsed().as_secs_f32();
        busy += took;
        worst = worst.max(took * 1000.0);
        let h = r.g.frame.hash();
        if h != last || r.g.steady {
            shown += 1;
            last = h
        }
    }
    Cost {
        name,
        updates: n as f32 / t,
        shown: shown as f32 / t,
        ms: busy * 1000.0 / n.max(1) as f32,
        worst,
        quads: r.g.frame.world.len() + r.g.frame.ui.len(),
    }
}
/// The longest single frame on walking into each place for the first time that session, in milliseconds.
pub fn entrances() -> Vec<(String, f32, f32)> {
    let places = [
        (MapId::Farm, 47, 23),
        (MapId::Town, 57, 47),
        (MapId::Forest, 30, 30),
        (MapId::Beach, 33, 30),
        (MapId::Mountain, 32, 20),
        (MapId::Inn, 8, 9),
    ];
    let mut v = vec![];
    for (season, ahead) in [(0, false), (3, false), (3, true)] {
        let mut r = Rig::world(season, 9, 11.0).at(MapId::FarmHouse, 5, 6, Dir::Down);
        r.run(30);
        for (m, x, y) in places {
            if ahead {
                // as if some time had been spent on the way there
                r.g.view.ahead = true;
                for _ in 0..40 {
                    std::thread::sleep(std::time::Duration::from_millis(50));
                    r.step()
                }
            }
            r.g.w.warp(m, x, y);
            let mut ms: Vec<f32> = (0..30)
                .map(|_| {
                    let a = Instant::now();
                    r.step();
                    a.elapsed().as_secs_f32() * 1000.0
                })
                .collect();
            ms.sort_by(f32::total_cmp);
            v.push((
                format!("{m:?}, {}{}", ["spring", "", "", "winter"][season as usize], if ahead { ", prepared" } else { "" }),
                ms[29],
                ms[28],
            ))
        }
    }
    v
}
/// The usual places, from busiest to idle.
pub fn report() -> Vec<Cost> {
    let farm = || Rig::world(1, 9, 11.0).at(MapId::Farm, 47, 23, Dir::Down).with(lived_in);
    let house = || Rig::world(0, 9, 11.0).at(MapId::FarmHouse, 5, 6, Dir::Down);
    let nil = |_: &mut Rig, _: f32| {};
    let menu = |r: Rig, f: bool| {
        let mut r = r;
        r.settle();
        r.i.focused = f;
        r.g.open(Menu::Bag(Tab::Items));
        r
    };
    let away = {
        let mut r = farm();
        r.i.focused = false;
        r
    };
    vec![
        measure("Walking about the farm", farm(), |r, t| {
            let (on, off) = if t % 2.0 < 1.0 { (Act::Left, Act::Right) } else { (Act::Right, Act::Left) };
            r.i.release(off);
            r.i.press(on)
        }),
        measure("Crossing the town", Rig::world(1, 9, 11.0).at(MapId::Town, 20, 47, Dir::Right), |r, t| {
            (r.g.w.p.x, r.g.w.p.y) = (320.0 + t * 200.0, 760.0)
        }),
        measure("Standing on the farm", farm(), nil),
        measure("Standing indoors", house(), nil),
        measure("Standing on the farm, saver mode", farm().with(|_| ()), |r, _| r.g.settings.power = 3),
        measure("Standing on the farm, autumn leaves", Rig::world(2, 9, 11.0).at(MapId::Farm, 47, 23, Dir::Down), nil),
        measure(
            "Standing on the farm, light snow",
            Rig::world(3, 9, 11.0).at(MapId::Farm, 47, 23, Dir::Down).with(|w| w.weather = Weather::Sun),
            nil,
        ),
        measure("Standing on the farm, snowfall", Rig::world(3, 9, 11.0).at(MapId::Farm, 47, 23, Dir::Down), nil),
        measure(
            "Standing in the square, rain",
            Rig::world(1, 9, 11.0).at(MapId::Town, 57, 47, Dir::Down).with(|w| w.weather = Weather::Rain),
            nil,
        ),
        measure("Standing in the square, night", Rig::world(1, 9, 22.0).at(MapId::Town, 57, 47, Dir::Down), nil),
        measure("Bag open", menu(farm(), true), nil),
        measure("Playing, window in background", away, nil),
        measure("Bag open, window in background", menu(farm(), false), nil),
    ]
}
