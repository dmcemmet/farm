//! Fights fought by a fair-to-middling player, to see that the mine gets harder at a steady pace and that every weapon
//! is worth picking up. It sees a monster draw back, takes a moment to notice, and doesn't always get out of the way.
use sim::arms::*;
use sim::data::*;
use sim::map::{MapId, G};
use sim::mine::*;
use sim::rng::Rng;
use sim::wear::*;
use sim::world::*;

/// Who goes down, and with what.
#[derive(Clone, Copy)]
pub struct Kit {
    pub floor: u32,
    pub arm: &'static str,
    /// Metal of the plain sword.
    pub tier: u8,
    pub level: usize,
    /// Metal of the armour: 0 for none, 6 for the best there is.
    pub armour: u8,
    /// With Torsten along.
    pub hired: bool,
}
/// How it went, on average.
#[derive(Clone, Copy, Default, Debug)]
pub struct Bout {
    /// Seconds to fell each monster.
    pub secs: f32,
    /// Health lost on the floor.
    pub lost: f32,
    /// How often it was all over.
    pub fell: f32,
}

/// Somebody with this kit, ready to go down.
fn arena(k: Kit, seed: u64) -> World {
    let mut w = World::new(seed, "F", "F", Avatar::default());
    w.outfit();
    w.p.xp[S_COMBAT] = if k.level == 0 { 0 } else { XP_TABLE[k.level - 1] };
    w.p.tiers.insert("sword".into(), k.tier);
    w.p.worn = [Slot::Head, Slot::Body, Slot::Feet].map(|slot| {
        let of = WEAR.iter().filter(|a| a.slot == slot && (k.armour == 6 || a.by == By::Anvil && a.biome + 1 == k.armour as u32));
        of.max_by_key(|a| a.guard).map(|a| it(a.id))
    });
    w.deepest = 100;
    if k.hired {
        w.flags.insert("hunter_stays".into());
        w.stats.insert("hunter_hired".into(), w.day + 1);
    }
    w.flags.insert("fighting".into());
    w.enter_floor(k.floor);
    w.objs.insert(MapId::Mine, Default::default());
    if let Some(m) = &mut w.mine {
        let (mw, mh) = (m.map.w, m.map.h);
        m.map.props.clear();
        for y in 3..mh - 2 {
            for x in 2..mw - 2 {
                m.map.set(x, y, G::CaveFloor)
            }
        }
        let (cx, cy) = (mw as f32 * 8.0, mh as f32 * 8.0);
        (w.p.x, w.p.y) = (cx, cy)
    }
    w.p.inv[0] = Some(Stack::new(it(k.arm), 1));
    w.p.sel = 0;
    w.freeze_time = true;
    w
}

/// One floor: `n` monsters of the place, or the end of the mine.
fn bout(k: Kit, seed: u64) -> (f32, f32, bool) {
    let mut w = arena(k, seed);
    let mut r = Rng::new(seed ^ 77);
    let boss = k.floor == 100;
    if !boss {
        w.set_monsters(4, &mut r)
    }
    if k.hired {
        w.find_company()
    }
    let n = if boss { 1 } else { 4 };
    let b = arm(k.arm).unwrap();
    let m = b.style.moves();
    let (mut t, mut lost) = (0.0, 0.0);
    // what it has noticed, and what it means to do
    let (mut seen, mut go, mut hold, mut tap) = (0.0f32, (0.0f32, 0.0f32, 0.0f32), 0.0f32, 0.0f32);
    let dt = 1.0 / 60.0;
    while t < 240.0 {
        let me = (w.p.x, w.p.y);
        let Some(mine) = &w.mine else { break };
        let far = |m: &Mon| ((m.x - me.0).powi(2) + (m.y - me.1).powi(2)).sqrt();
        let Some(foe) = mine.mons.iter().filter(|m| !m.dead).min_by(|a, b| far(a).total_cmp(&far(b))) else { break };
        let (l, dx, dy) = (far(foe).max(1.0), foe.x - me.0, foe.y - me.1);
        let (ux, uy) = (dx / l, dy / l);
        let winding = mine.mons.iter().find(|m| m.state == WIND && far(m) < 80.0 && !matches!(m.k().ai, Ai::Shoot));
        let shot = mine.shots.iter().find(|s| {
            let (sx, sy) = (me.0 - s.x, me.1 - 9.0 - s.y);
            sx * s.vx + sy * s.vy > 0.0 && sx * sx + sy * sy < 40.0 * 40.0
        });
        let mut c = Control::default();
        if winding.is_some() || shot.is_some() {
            seen += dt
        } else {
            seen = 0.0
        }
        go.2 -= dt;
        tap -= dt;
        let want = if foe.state == HID {
            14.0
        } else if b.style == Style::Staff {
            85.0
        } else {
            (b.reach - 8.0).max(14.0)
        };
        if seen > 0.28 + r.f() * 0.1 && go.2 <= 0.0 {
            seen = -0.6;
            if r.chance(0.6) {
                // out of the way, to one side and back
                let side = if r.chance(0.5) { 1.0 } else { -1.0 };
                go = (-uy * side * 0.8 - ux * 0.6, ux * side * 0.8 - uy * 0.6, 0.35);
                c.jump = true
            }
        }
        if go.2 > 0.0 {
            (c.mx, c.my) = (go.0, go.1)
        } else if l > want {
            (c.mx, c.my) = (ux, uy)
        } else if b.style == Style::Staff && l < 50.0 {
            (c.mx, c.my) = (-ux, -uy)
        }
        let near = l < if b.style == Style::Staff { b.reach - 10.0 } else { b.reach + 2.0 };
        c.aim = Some((foe.x, foe.y - 6.0));
        if hold > 0.0 {
            hold -= dt;
            c.use_held = hold > 0.0 || !near && hold > -1.0;
            if c.use_held && hold <= 0.0 {
                hold = 0.01
            }
        } else if near && tap <= 0.0 && foe.state != HID || near && foe.state == HID && l < 26.0 && tap <= 0.0 {
            c.use_pressed = true;
            tap = b.dur * 0.8 + 0.06 + r.f() * 0.08;
            // a charged one now and then, while it can't hit back
            if matches!(foe.state, REST) && r.chance(0.5) || r.chance(0.08) {
                hold = b.dur + m.charge + 0.08
            }
        }
        let h = w.p.health;
        w.tick(dt, &c);
        lost += (h - w.p.health).max(0.0);
        // it goes on, so as to see how much it would have taken
        if w.p.map != MapId::Mine || w.scene.is_some() {
            break;
        }
        w.p.health = w.p.max_health;
        t += dt
    }
    (t / n as f32, lost, lost >= w.p.max_health)
}

/// The average of so many fights.
pub fn fight(k: Kit, trials: u64) -> Bout {
    let mut b = Bout::default();
    for s in 0..trials {
        let (a, l, f) = bout(k, s * 31 + k.floor as u64);
        b.secs += a;
        b.lost += l;
        b.fell += f as i32 as f32
    }
    let n = trials as f32;
    Bout { secs: b.secs / n, lost: b.lost / n, fell: b.fell / n }
}

/// What somebody who keeps up would have at a floor: the metal of the sword, and the skill.
pub fn fair(floor: u32) -> (u8, usize) {
    let tier = match floor {
        0..=9 => 0,
        10..=26 => 1,
        27..=46 => 2,
        47..=66 => 3,
        67..=88 => 4,
        _ => 5,
    };
    (tier, [0, 1, 2, 2, 3, 4, 5, 5, 6, 7, 8][(floor / 10) as usize])
}

/// The same fight alone and with Torsten, in fair gear.
pub fn helped(floor: u32, trials: u64) -> (Bout, Bout) {
    let (tier, level) = fair(floor);
    let go = |hired| fight(Kit { floor, arm: "sword", tier, level, armour: tier, hired }, trials);
    (go(false), go(true))
}

/// The tables, for looking at.
pub fn report() {
    let trials = 40;
    let row = |floor: u32, arm: &'static str| {
        let (tier, level) = fair(floor);
        fight(Kit { floor, arm, tier, level, armour: 0, hired: false }, trials)
    };
    let clad = |floor: u32, armour: u8| {
        let (tier, level) = fair(floor);
        fight(Kit { floor, arm: "sword", tier, level, armour, hired: false }, trials)
    };
    println!(
        "the plain sword, kept up with\n{:>5} {:>6} {:>6} {:>5} | {:>12} | {:>12}",
        "floor", "secs", "lost", "fell", "fair armour", "the best"
    );
    let floors: Vec<u32> = vec![2, 5, 9, 14, 19, 22, 28, 34, 39, 42, 48, 54, 59, 62, 68, 74, 79, 82, 88, 94, 99, 100];
    std::thread::scope(|s| {
        let v: Vec<_> = floors.iter().map(|f| s.spawn(move || (row(*f, "sword"), clad(*f, fair(*f).0), clad(*f, 6)))).collect();
        for (f, h) in floors.iter().zip(v) {
            let (b, a, t) = h.join().unwrap();
            println!(
                "{f:>5} {:>6.1} {:>6.0} {:>4.0}% | {:>6.0} {:>4.0}% | {:>6.0} {:>4.0}%",
                b.secs,
                b.lost,
                b.fell * 100.0,
                a.lost,
                a.fell * 100.0,
                t.lost,
                t.fell * 100.0
            )
        }
    });
    println!("\nalone, and with Torsten hired\n{:>5} {:>11} {:>13}", "floor", "secs", "lost");
    std::thread::scope(|s| {
        let fl = [5, 14, 28, 34, 48, 54, 68, 74, 88, 94];
        let v: Vec<_> = fl.map(|f| s.spawn(move || helped(f, trials))).into_iter().collect();
        let (mut secs, mut lost) = (0.0, 0.0);
        for (f, h) in fl.iter().zip(v) {
            let (a, b) = h.join().unwrap();
            println!("{f:>5} {:>5.1} {:>5.1} {:>6.0} {:>6.0}", a.secs, b.secs, a.lost, b.lost);
            (secs, lost) = (secs + b.secs / a.secs / 10.0, lost + b.lost / a.lost / 10.0)
        }
        println!("with him, {:.0}% of the time and {:.0}% of the harm", secs * 100.0, lost * 100.0)
    });
    println!("\nweapons in the middle of where they are found, and at the start of the next stretch");
    std::thread::scope(|s| {
        let v: Vec<_> = BLADES
            .iter()
            .map(|b| {
                let f = (b.biome * 20 + 12).min(94);
                s.spawn(move || (f, row(f, b.id), row(f, "sword"), row((f + 12).min(99), b.id)))
            })
            .collect();
        for (b, h) in BLADES.iter().zip(v) {
            let (f, a, s, n) = h.join().unwrap();
            println!(
                "{:14} {:6} floor {f:>2}: {:>4.1}s {:>4.0} | sword {:>4.1}s {:>4.0} | {:>4.0}% as quick, later {:>4.1}s {:>4.0}",
                b.id,
                format!("{:?}", b.style),
                a.secs,
                a.lost,
                s.secs,
                s.lost,
                s.secs / a.secs * 100.0,
                n.secs,
                n.lost
            )
        }
    })
}

/// Frames of a fight, each in a cell of its own: `what` is a weapon, or a monster.
pub fn frames(what: &str) -> art::canvas::Img {
    use crate::*;
    let blade = arm(what);
    let kind = MONSTERS.iter().position(|m| m.id == what);
    let floor = blade.map_or(1, |b| b.biome * 20 + 3).max(kind.map_or(1, |k| MONSTERS[k].biome.min(4) * 20 + 3));
    let (cw, ch, cols, rows) = (150, 116, 8, if kind.is_some() { 5 } else { 6 });
    let mut out = art::canvas::Img::new(cw * cols, ch * rows);
    let k = Kit { floor, arm: blade.map_or("sword", |b| b.id), tier: 3, level: 5, armour: 0, hired: false };
    for row in 0..rows {
        let mut r = Rig::world(1, 9, 13.0);
        r.g.w = arena(k, 4);
        r.g.w.min = 780.0;
        let (px, py) = (r.g.w.p.x, r.g.w.p.y);
        let mut q = Rng::new(3);
        r.g.w.set_monsters(3, &mut q);
        let big = row >= 4;
        if let Some(m) = &mut r.g.w.mine {
            for (i, o) in m.mons.iter_mut().enumerate() {
                if let Some(k) = kind {
                    o.kind = k;
                    o.state = if o.k().ai == Ai::Ambush && row == 0 { HID } else { ROAM };
                    (o.hp, o.max) = (900, 900);
                    let a = i as f32 * 2.1 + row as f32;
                    (o.x, o.y) = (px + a.cos() * 45.0, py + a.sin() * 32.0);
                    o.t = 0.1 + i as f32 * 0.5
                } else {
                    // they stand still for it
                    (o.hp, o.max, o.reel) = (9000, 9000, if row == 5 { 9.0 } else { 0.0 });
                    o.t = 99.0;
                    let a = [0.0f32, 0.7, -0.6][i] + [0.0, 1.0, 2.0, -1.0, 0.0, 1.0][row as usize] * std::f32::consts::FRAC_PI_2;
                    let far = blade.map_or(30.0, |b| if b.style == Style::Staff { 55.0 } else { b.reach - 4.0 });
                    (o.x, o.y) = (px + a.cos() * far, py + a.sin() * far * 0.8)
                }
            }
        }
        r.settle();
        r.g.w.p.dir = [Dir::Right, Dir::Down, Dir::Left, Dir::Up, Dir::Right, Dir::Down][row as usize];
        // the charge itself isn't worth eight pictures
        let step = |r: &mut Rig, n: usize| {
            for _ in 0..n {
                if let (None, Some(m)) = (kind, &mut r.g.w.mine) {
                    m.mons.iter_mut().filter(|o| o.state != STRIKE).for_each(|o| o.t = 99.0)
                }
                r.g.w.p.health = 100.0;
                r.step()
            }
        };
        if big && kind.is_none() {
            r.i.press(Act::Use);
            step(&mut r, blade.map_or(70, |b| ((b.dur + b.style.moves().charge) * 60.0) as usize + 8));
        }
        for f in 0..cols {
            if kind.is_none() && !big && f % 5 == 0 {
                r.i.press(Act::Use)
            }
            if f > 0 {
                step(&mut r, if kind.is_some() { 9 } else { 4 });
            }
            if f == 1 || !big {
                r.i.release(Act::Use)
            }
            let im = r.picture();
            let (w, h) = (im.w, im.h);
            let k = r.g.frame.scale;
            let (x0, y0) = (w / 2 - cw / 2 * k, h / 2 - (ch / 2 + 6) * k);
            for y in 0..ch - 2 {
                for x in 0..cw - 2 {
                    out.set(f * cw + x, row * ch + y, im.get(x0 + x * k, y0 + y * k))
                }
            }
        }
    }
    out
}

/// A moment out of a fight on `floor`, `at` steps after the button went down, or came up after a charge.
pub fn moment(floor: u32, arm: &'static str, charged: bool, at: usize, seed: u64) -> crate::Rig {
    let mut r = crate::Rig::world(1, 9, 13.0);
    r.g.w = arena(Kit { floor, arm, tier: 3, level: 5, armour: 0, hired: false }, 4);
    r.g.w.min = 780.0;
    let (px, py) = (r.g.w.p.x, r.g.w.p.y);
    if floor < 100 {
        r.g.w.set_monsters(5, &mut Rng::new(seed));
    }
    let b = sim::arms::arm(arm).unwrap();
    let staff = b.style == Style::Staff;
    if let Some(m) = &mut r.g.w.mine {
        for (i, o) in m.mons.iter_mut().enumerate() {
            let a = [0.1f32, 2.2, -0.9, 3.6, 1.2][i];
            let far = if floor == 100 { 64.0 } else { [if staff { 58.0 } else { 30.0 }, 36.0, 62.0, 74.0, 80.0][i] };
            (o.x, o.y) = (px + a.cos() * far, py + a.sin() * far * 0.8);
            (o.hp, o.max) = (o.hp * 5, o.max * 5);
            o.state = ROAM;
            o.t = 99.0
        }
    }
    r.settle();
    if let Some(m) = &mut r.g.w.mine {
        for (i, o) in m.mons.iter_mut().enumerate() {
            if i > 0 {
                (o.state, o.len, o.t) = (WIND, 9.0, 4.5)
            }
        }
    }
    r.g.w.p.dir = Dir::Right;
    r.i.press(crate::Act::Use);
    if charged {
        r.run(((b.dur + b.style.moves().charge) * 60.0) as usize + 12);
        r.i.release(crate::Act::Use);
    }
    r.run(at);
    r
}
