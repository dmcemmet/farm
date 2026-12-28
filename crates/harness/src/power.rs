//! What the game costs to run. Plays scenes at the pace the game itself asks for and counts
//! how often the graphics card would really be woken.
use crate::*;
use std::time::Instant;

pub struct Cost {
    pub name: &'static str,
    pub updates: f32,
    pub shown: f32,
    pub ms: f32,
    pub quads: usize,
}
const SECS: f32 = 6.0;
fn measure(name: &'static str, mut r: Rig, mut each: impl FnMut(&mut Rig, f32)) -> Cost {
    r.run(60);
    let (mut t, mut n, mut last, mut shown) = (0.0, 0, 0, 0);
    let mut busy = 0.0;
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
        busy += a.elapsed().as_secs_f32();
        let h = r.g.frame.hash();
        if h != last {
            shown += 1;
            last = h
        }
    }
    Cost {
        name,
        updates: n as f32 / t,
        shown: shown as f32 / t,
        ms: busy * 1000.0 / n.max(1) as f32,
        quads: r.g.frame.world.len() + r.g.frame.ui.len(),
    }
}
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
        measure("Standing on the farm", farm(), nil),
        measure("Standing indoors", house(), nil),
        measure("Standing on the farm, saver mode", farm().with(|_| ()), |r, _| r.g.settings.power = 3),
        measure("Bag open", menu(farm(), true), nil),
        measure("Playing, window in background", away, nil),
        measure("Bag open, window in background", menu(farm(), false), nil),
    ]
}
