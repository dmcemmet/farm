//! Villagers at work and at rest: where their hands go, what is in them, and what flies off it.
use crate::canvas::*;
use crate::chars::Pose;
use sim::data::Look;
use sim::life::Doing::{self, *};
use sim::Dir;

/// Something held or stood nearby. `x`, `y`: its middle, from the feet across and the shoulders down. `z`: in front of or behind the body.
#[derive(Clone, Copy, Debug)]
pub struct Item {
    pub kind: &'static str,
    pub f: u8,
    pub x: i32,
    pub y: i32,
    pub z: i32,
}
/// Little marks in the air: a kind, where it starts, and how far through its short life it is.
#[derive(Clone, Copy, Debug)]
pub struct Puff {
    pub kind: Bit,
    pub x: i32,
    pub y: i32,
    pub k: f32,
}
/// What flies off people's work.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Bit {
    Spark,
    Chip,
    Steam,
    Drop,
    Dust,
    Note,
    Crumb,
    Ball,
}
/// A moment of somebody doing something: how they stand, what they hold, and what flies off it.
#[derive(Clone, Debug)]
pub struct Act {
    pub pose: Pose,
    pub dir: Dir,
    pub lift: i32,
    pub items: Vec<Item>,
    pub puffs: Vec<Puff>,
}

/// How far above the feet the shoulders are.
pub fn shoulder(l: &Look, sit: bool) -> i32 {
    let (h0, th, ..) = crate::chars::body(&l.build);
    let child = l.build == "child";
    let neck = if child { 1 } else { 2 };
    let drop = if sit { (crate::chars::CH - 3 - (h0 + 12 + neck + th) - if child { 5 } else { 7 }).clamp(0, 7) } else { 0 };
    45 - (h0 + 12 + neck + drop)
}

/// One moment of `d` for somebody facing `dir`. Written facing right for anything from the side; `Left` is mirrored by whoever draws it.
pub fn act(d: Doing, dir: Dir, sit: bool, t: f32) -> Act {
    let side = matches!(dir, Dir::Left | Dir::Right);
    let behind = if dir == Dir::Up { -1 } else { 1 };
    let mut a = Act { pose: if sit { Pose::Sit } else { Pose::Walk(0) }, dir, lift: 0, items: vec![], puffs: vec![] };
    let hands = |lx: i32, ly: i32, rx: i32, ry: i32| Pose::Reach(sit, lx as i8, ly as i8, rx as i8, ry as i8);
    let beat = |rate: f32, n: u32| ((t * rate) as u32 % n) as i32;
    // work a while, then ease off and look about
    let round = |on: f32, off: f32| -> Option<f32> {
        let k = t % (on + off);
        (k < on).then_some(k)
    };
    let item = |kind: &'static str, f: i32, x: i32, y: i32| Item { kind, f: f as u8, x, y, z: behind };
    let table = if side { hands(4, 5, 6, 5) } else { hands(-4, 5, 4, 5) };
    // how far into it their back goes, for work done on the feet
    let mut stoop: Option<i8> = None;
    match d {
        Idle | Chat | Stroll | Gaze => {
            // weight from foot to foot, a glance, a hand to talk with
            if d == Chat {
                if let Some(k) = round(2.4, 3.6) {
                    let up = (k * 3.0) as i32 % 2;
                    a.pose = if side { hands(3, 6, 7, 2 - up * 2) } else { hands(-5, 6, 7, 1 - up * 2) }
                } else if sit {
                    a.pose = table
                }
            } else if d == Gaze {
                if round(3.0, 5.0).is_some() {
                    a.pose = if side { hands(2, 6, 6, -5) } else { hands(-5, 6, 4, -5) }
                }
            } else if !sit && dir == Dir::Down {
                let k = t % 11.0;
                if k > 9.2 {
                    a.dir = Dir::Left
                } else if (4.0..5.2).contains(&k) {
                    a.dir = Dir::Right
                }
            }
        }
        Warm => {
            let r = beat(2.0, 2);
            a.pose = if side { hands(8, 2, 8, 4 - r) } else { hands(-4, 2 + r, 4, 3 - r) };
            stoop = Some(1)
        }
        // `t` counts from nothing here: up the ladder, a match to the wick, and down again
        Light => {
            a.dir = Dir::Up;
            let k = (t * 1.1) % 2.2;
            a.lift = if k < 0.6 {
                (k * 10.0) as i32
            } else if k > 1.8 {
                6 - ((k - 1.8) * 15.0) as i32
            } else {
                6
            };
            a.pose = if k < 0.6 || k > 1.8 {
                if beat(6.0, 2) == 0 {
                    hands(-4, -3, 4, 1)
                } else {
                    hands(-4, 1, 4, -3)
                }
            } else {
                hands(-4, 0, 4, -10)
            };
            a.items.push(Item { kind: "ladder", f: 0, x: 0, y: a.lift - 4, z: -2 });
            if (0.9..1.8).contains(&k) {
                a.items.push(Item { kind: "flame", f: beat(9.0, 2) as u8, x: 4, y: -15, z: 1 })
            }
        }
        Deliver => {
            let k = t % 3.0;
            a.pose = if k < 1.6 {
                if side {
                    hands(3, 4, 9, 0)
                } else {
                    hands(-4, 4, 4, -2)
                }
            } else {
                hands(-4, 5, 2, 6)
            };
            a.items.push(Item {
                kind: "letter",
                f: 0,
                x: if side {
                    11
                } else if k < 1.6 {
                    4
                } else {
                    2
                },
                y: if k < 1.6 { -2 } else { 5 },
                z: 1,
            })
        }
        Wash => {
            let r = beat(5.0, 2);
            stoop = Some(1);
            a.pose = if round(1.6, 1.0).is_some() { hands(-3, -3 + r, 3, -3 + r) } else { hands(-4, 4, 4, 4) };
            for (x, k) in [(-6, 0.0), (6, 0.5), (1, 0.3)] {
                a.puffs.push(Puff { kind: Bit::Drop, x, y: -4, k: (t * 1.4 + k) % 1.0 })
            }
        }
        // behind a door, and nobody's business
        Privy | Bathe => {}
        Eat => {
            a.pose = table;
            if let Some(k) = round(4.0, 2.5) {
                let up = (k * 2.5) as i32 % 2 == 1;
                if up {
                    a.pose = if side { hands(5, 5, 7, -3) } else { hands(-4, 5, 4, -2) };
                    if dir != Dir::Up {
                        a.items.push(item("fork", 0, if side { 8 } else { 3 }, -5))
                    }
                }
            }
        }
        Drink => {
            // the cup stays below the nose: a face is worth more than a mug
            a.pose = table;
            if round(1.6, 4.0).is_some() && dir != Dir::Up {
                a.pose = if side { hands(4, 5, 8, 1) } else { hands(-3, 3, 3, 1) };
                a.items.push(item("mug", 0, if side { 11 } else { 1 }, 1))
            }
        }
        Cards => {
            let k = t % 7.0;
            a.pose = if k < 1.0 {
                if side {
                    hands(5, 2, 9, 4)
                } else {
                    hands(-3, 2, 5, 6)
                }
            } else {
                if side {
                    hands(5, 2, 6, 2)
                } else {
                    hands(-3, 2, 3, 2)
                }
            };
            if dir != Dir::Up {
                a.items.push(item("cards", 0, if side { 7 } else { 0 }, 0))
            }
        }
        Cheer => {
            // out in front and up, towards the others; never in front of anybody's head
            let r = beat(5.0, 2);
            a.lift = r;
            stoop = Some(r as i8);
            if side {
                a.pose = hands(6, 3, 10, -1 - r);
                a.items.push(item("mug", 0, 14, -3 - r))
            } else if dir == Dir::Down {
                a.pose = hands(-3, 2, 3, 2 - r);
                a.items.push(item("mug", 0, 1, 1 - r))
            } else {
                a.pose = hands(-6, 0, 6, 0)
            }
        }
        Picnic => {
            let k = t % 9.0;
            a.pose = if k < 3.0 {
                Pose::Reach(true, 5, 5, 7, if (k * 2.0) as i32 % 2 == 1 { -1 } else { 5 })
            } else if k < 6.0 {
                Pose::Reach(true, 4, 6, 8, 2)
            } else {
                Pose::Reach(true, 4, 6, 6, 6)
            };
            a.items.push(Item { kind: "blanket", f: 0, x: 8, y: 17, z: -30 })
        }
        Kite => {
            let sway = ((t * 0.9).sin() * 6.0) as i32;
            a.pose = hands(4, 0, 7, -4);
            stoop = Some(if sway > 0 { -1 } else { 0 });
            a.dir = Dir::Right;
            a.items.push(Item { kind: "kite", f: 0, x: 30 + sway, y: -52 + ((t * 1.3).cos() * 5.0) as i32, z: 60 })
        }
        Catch => {
            let k = (t * 0.7) % 2.0;
            let mine = k < 1.0;
            // a stretch to throw it, and a stretch to catch
            stoop = Some(if k < 0.25 || k > 1.85 {
                1
            } else if k > 0.9 && mine {
                -1
            } else {
                0
            });
            a.pose = if !mine {
                hands(8, 0, 9, 1)
            } else if k < 0.25 {
                hands(3, 2, 8, -4)
            } else {
                hands(5, 3, 7, 3)
            };
            a.puffs.push(Puff { kind: Bit::Ball, x: 8, y: 0, k: k / 2.0 })
        }
        Dance => {
            // step, hop, and every other bar a turn under the arm
            let k = beat(5.0, 16);
            let hop = k % 2;
            a.lift = hop * 2;
            if k < 10 {
                a.pose = if k / 2 % 2 == 0 { hands(8, 1, 9, -2) } else { hands(8, -2, 9, 1) }
            } else {
                a.dir = [Dir::Right, Dir::Down, Dir::Left, Dir::Up, Dir::Right, Dir::Right][(k - 10) as usize];
                if dir == Dir::Left {
                    a.dir = match a.dir {
                        Dir::Left => Dir::Right,
                        Dir::Right => Dir::Left,
                        d => d,
                    }
                }
                a.pose = if matches!(a.dir, Dir::Down | Dir::Up) { hands(-9, -7, 9, -7) } else { hands(6, -8, 7, -8) }
            }
        }
        Strum => {
            let r = beat(6.0, 4);
            a.pose = if side { hands(7, 1, 3, 3 + r % 2 * 2) } else { hands(-7, 1, 2, 3 + r % 2 * 2) };
            a.items.push(item("lute", 0, if side { 3 } else { -1 }, 4));
            a.lift = r / 2 % 2;
            a.puffs.push(Puff { kind: Bit::Note, x: 8, y: -10, k: (t * 0.5) % 1.0 });
            a.puffs.push(Puff { kind: Bit::Note, x: -9, y: -8, k: (t * 0.5 + 0.5) % 1.0 })
        }
        Pipe => {
            let r = beat(4.0, 4);
            a.pose = if side { hands(6, -1, 4, -1) } else { hands(-2, -1, 3, -1) };
            if dir != Dir::Up {
                a.items.push(item("reedpipe", 0, if side { 7 } else { 0 }, if side { -3 } else { -1 }))
            }
            a.lift = r / 2 % 2;
            a.puffs.push(Puff { kind: Bit::Note, x: if side { 10 } else { 7 }, y: -11, k: (t * 0.45) % 1.0 })
        }
        Keys => {
            // up and down the keyboard, one hand after the other
            let r = beat(5.0, 8);
            let (l, q) = ([0, 1, 2, 3, 2, 1, 0, 1][r as usize], [3, 2, 1, 0, 1, 2, 3, 2][r as usize]);
            a.pose = hands(-7 + l, 2 + r % 2, 3 + q, 3 - r % 2);
            a.lift = r / 4 % 2;
            a.puffs.push(Puff { kind: Bit::Note, x: 9, y: -11, k: (t * 0.45) % 1.0 });
            a.puffs.push(Puff { kind: Bit::Note, x: -9, y: -14, k: (t * 0.45 + 0.5) % 1.0 })
        }
        Squeeze => {
            let r = [0, 1, 2, 1][beat(4.0, 4) as usize];
            a.pose = hands(-5 - r, 4, 5 + r, 4);
            a.items.push(item("squeezebox", r, 0, 5));
            a.lift = r / 2;
            a.puffs.push(Puff { kind: Bit::Note, x: 10, y: -9, k: (t * 0.45) % 1.0 })
        }
        Serve => {
            if round(3.6, 3.4).is_some() {
                let r = [0, 2, 4, 2][beat(5.0, 4) as usize];
                stoop = Some(1);
                a.pose = hands(-5, 5, 1 + r, 5);
                a.items.push(item("rag", 0, 1 + r, 7))
            } else if t % 21.0 > 17.0 {
                a.pose = hands(-3, 3, 4, 2);
                a.items.push(item("mug", 0, 0, 2))
            }
        }
        Cook => {
            if round(5.0, 2.0).is_some() {
                let r = beat(5.0, 4);
                let x = [3, 5, 7, 5][r as usize];
                a.pose = if side { hands(5, 4, 5 + r % 2 * 2, 3) } else { hands(-5, 3, x + 1, 1) };
                a.items.push(item("ladle", 0, if side { 9 } else { x + 3 }, -1))
            }
            a.puffs.push(Puff { kind: Bit::Steam, x: 2, y: -16, k: (t * 0.6) % 1.0 });
            a.puffs.push(Puff { kind: Bit::Steam, x: -5, y: -14, k: (t * 0.6 + 0.5) % 1.0 })
        }
        Knead => {
            if round(4.8, 2.4).is_some() {
                let r = beat(4.0, 2);
                a.pose = if side { hands(6 + r * 2, 4 + r, 6 + r * 2, 4 + r) } else { hands(-4, 3 + r * 2, 4, 3 + r * 2) };
                stoop = Some(r as i8 * if side { 1 } else { 2 });
                if r == 1 {
                    a.puffs.push(Puff { kind: Bit::Dust, x: 7, y: 2, k: (t * 4.0) % 1.0 })
                }
            } else {
                a.pose = if side { hands(4, 0, 6, -3) } else { hands(-5, 5, 5, -4) }
            }
        }
        Stir => {
            let r = beat(4.0, 4) as usize;
            let x = [-4, 0, 4, 0][r];
            let y = [2, 4, 2, 0][r];
            stoop = Some((r < 3) as i8);
            a.pose = if side { hands(7, 2 + y / 2, 8, y) } else { hands(x - 2, y, x + 2, y) };
            a.items.push(item("ladle", 0, if side { 10 } else { 9 }, -2 + y / 2));
            a.puffs.push(Puff { kind: Bit::Steam, x: 0, y: -18, k: (t * 0.5) % 1.0 })
        }
        Hammer => {
            if round(5.4, 2.6).is_some() {
                let k = beat(12.0, 8) as usize;
                let r = [0, 0, 0, 0, 1, 2, 2, 2][k];
                stoop = Some([0, -1, -1, -1, 0, 1, 1, 1][k]);
                let (x, y) = [(5, -9), (8, -3), (8, 4)][r as usize];
                a.pose = if side { hands(6, 5, x, y) } else { hands(-5, 4, x, y) };
                a.items.push(item("hammer", r, x + [0, 4, 4][r as usize], y - [5, 3, 0][r as usize]));
                if r == 2 {
                    for (i, x) in [(0, 9), (1, 12), (2, 6)] {
                        a.puffs.push(Puff { kind: Bit::Spark, x, y: 5 - i, k: (t * 6.0) % 1.0 * 0.6 + i as f32 * 0.1 })
                    }
                }
            } else {
                a.pose = if side { hands(3, 6, 5, -6) } else { hands(-5, 6, 4, -6) }
            }
        }
        Saw => {
            if round(5.0, 2.5).is_some() {
                let r = [0, 2, 4, 2][beat(6.0, 4) as usize];
                stoop = Some(1 + (r == 4) as i8);
                a.pose = if side { hands(8, 5, 4 + r, 4) } else { hands(-6, 4, 5, 1 + r) };
                a.items.push(item("saw", 0, if side { 10 + r } else { 10 }, if side { 5 } else { r }));
                a.puffs.push(Puff { kind: Bit::Chip, x: 9, y: 7, k: (t * 3.0) % 1.0 })
            }
        }
        Chop => {
            if round(6.0, 3.0).is_some() {
                let k = beat(10.0, 13) as usize;
                let r = [0, 0, 0, 0, 0, 0, 1, 2, 2, 2, 2, 2, 1][k];
                stoop = Some([0, 0, -1, -1, -1, -1, 1, 2, 2, 2, 2, 1, 1][k]);
                let (x, y) = [(3, -9), (9, -4), (9, 4)][r as usize];
                a.pose = hands(x - 1, y + 1, x, y);
                a.items.push(item("axe", r, x + [-3, 4, 5][r as usize], y - [4, 4, -1][r as usize]));
                if r == 2 {
                    for i in 0..3 {
                        a.puffs.push(Puff { kind: Bit::Chip, x: 12 + i * 2, y: 9, k: (t * 2.5 + i as f32 * 0.2) % 1.0 })
                    }
                }
            }
            a.items.push(Item { kind: "stump", f: 0, x: 17, y: 16, z: -1 })
        }
        Dig => {
            if round(5.0, 3.0).is_some() {
                let k = beat(10.0, 12) as usize;
                let r = [0, 0, 0, 0, 0, 1, 2, 2, 2, 2, 2, 1][k];
                stoop = Some([0, 0, -1, -1, -1, 1, 3, 3, 3, 2, 2, 1][k]);
                let (x, y) = [(4, -8), (9, -3), (9, 5)][r as usize];
                a.pose = if side { hands(x - 1, y + 1, x, y) } else { hands(-3, 0, x, y) };
                a.items.push(item("pick", r, x + [-2, 4, 4][r as usize], y - [5, 4, -1][r as usize]));
                if r == 2 {
                    for i in 0..3 {
                        a.puffs.push(Puff { kind: Bit::Dust, x: 12 + i * 2, y: 12, k: (t * 2.5 + i as f32 * 0.2) % 1.0 })
                    }
                }
            }
        }
        Weave => {
            let r = beat(3.0, 4);
            stoop = Some((r % 2) as i8);
            a.pose = hands([-7, -3, 1, -3][r as usize], 1, [-1, 3, 7, 3][r as usize], 1 + r % 2 * 2)
        }
        Write | Learn => {
            if round(4.2, 3.0).is_some() {
                let r = beat(6.0, 3);
                a.pose = if side { hands(5, 5, 6 + r, 4) } else { hands(-4, 5, 2 + r, 4) };
                if dir != Dir::Up {
                    a.items.push(item("quill", 0, if side { 8 + r } else { 5 + r }, 1));
                    if !sit {
                        a.items.push(item("pad", 0, if side { 8 } else { 1 }, 6))
                    }
                }
            } else if d == Learn && t % 29.0 > 22.0 {
                a.pose = if side { hands(4, 5, 4, -11) } else { hands(-4, 5, 6, -11) }
            }
            // me, me!
            else {
                a.pose = if side { hands(5, 5, 6, -3) } else { hands(-4, 5, 4, -3) }
            }
        }
        Teach => {
            let r = (t * 0.4) as i32 % 3;
            a.pose = [hands(-5, 5, 9, -3), hands(-7, 1, 7, 1), hands(-5, 5, 5, -7)][r as usize];
            if r != 1 {
                a.items.push(item("pointer", 0, if r == 0 { 13 } else { 8 }, if r == 0 { -8 } else { -13 }))
            }
        }
        Tinker => {
            if round(4.5, 2.5).is_some() {
                let r = beat(5.0, 2);
                a.pose = if side { hands(6, 3, 6 + r, 2) } else { hands(-3, 3, 3 + r, 2) };
                if dir != Dir::Up {
                    a.items.push(item("watch", r, if side { 8 } else { 0 }, 3))
                }
            } else {
                a.pose = if side { hands(5, 4, 7, -3) } else { hands(-4, 5, 4, -4) }
            }
        }
        Dust => {
            if round(4.0, 2.4).is_some() {
                let r = beat(6.0, 2);
                stoop = Some(-1);
                a.pose = if side { hands(3, 6, 8, -4 + r * 3) } else { hands(-5, 6, 5 + r * 3, -7) };
                a.items.push(item("duster", r, if side { 11 } else { 7 + r * 3 }, if side { -7 + r * 3 } else { -12 }));
                a.puffs.push(Puff { kind: Bit::Dust, x: 11, y: -10, k: (t * 2.0) % 1.0 })
            }
        }
        Sweep => {
            if round(5.0, 2.0).is_some() {
                let r = [0, 2, 4, 2][beat(4.0, 4) as usize];
                stoop = Some((r > 0) as i8);
                a.pose = if side { hands(3 + r, 1, 5 + r, 5) } else { hands(r - 3, 1, r, 5) };
                a.items.push(item("broom", 0, if side { 7 + r } else { r }, 7));
                if r == 4 {
                    a.puffs.push(Puff { kind: Bit::Dust, x: 14, y: 17, k: (t * 2.0) % 1.0 })
                }
            } else {
                a.pose = hands(3, 0, 5, 0);
                a.items.push(item("broom", 0, 6, 7))
            }
        }
        Coil => {
            let r = [0, 1, 2, 1][beat(3.0, 4) as usize];
            stoop = Some((r > 0) as i8);
            a.pose = if side { hands(5, 4, 6, 1 + r * 2) } else { hands(-4, 4, 4, 1 + r * 2) };
            a.items.push(item("coil", r % 2, if side { 6 } else { 0 }, 6))
        }
        Net => {
            let r = beat(3.0, 4);
            stoop = Some(1);
            a.pose = if side { hands(5, 4, 6 + r % 2, 1 + r) } else { hands(-4, 4, 3 + r % 2, 1 + r) };
            if dir != Dir::Up {
                a.items.push(item("net", 0, if side { 7 } else { 0 }, 8))
            }
        }
        Tend => {
            let r = beat(2.0, 3);
            a.pose = Pose::Reach(true, 5, 7, 8, 7 + r as i8 % 2);
            a.puffs.push(Puff { kind: Bit::Dust, x: 10, y: 10, k: (t * 1.2) % 1.0 })
        }
        Fish => {
            let r = if t % 13.0 > 11.2 { 1 + beat(5.0, 2) } else { 0 };
            // something is on: heave
            if r > 0 {
                stoop = Some(1 - r as i8)
            }
            a.pose = if side { hands(5, 4, 8, 2 - r * 2) } else { hands(1, 4, 5, 2 - r * 2) };
            a.items.push(item(
                if side {
                    "rod"
                } else if dir == Dir::Up {
                    "rodup"
                } else {
                    "roddown"
                },
                0,
                if side { 19 } else { 7 },
                if side {
                    -4 - r * 2
                } else if dir == Dir::Up {
                    -14 - r
                } else {
                    10 - r
                },
            ));
            if r > 0 && side {
                a.puffs.push(Puff { kind: Bit::Drop, x: 30, y: 12, k: (t * 2.0) % 1.0 })
            }
        }
        Water => {
            if round(3.5, 2.0).is_some() {
                a.pose = hands(6, 3, 8, 1);
                stoop = Some(1);
                a.items.push(item("can", 1, 13, 2));
                for i in 0..3 {
                    a.puffs.push(Puff { kind: Bit::Drop, x: 19 + i, y: 4, k: (t * 2.2 + i as f32 * 0.33) % 1.0 })
                }
            } else {
                a.pose = hands(3, 6, 5, 6);
                a.items.push(item("can", 0, 9, 8))
            }
        }
        Rake => {
            // reach, and haul it back
            let k = if round(6.0, 2.5).is_some() { beat(6.0, 8) as usize } else { 0 };
            let r = [0, 2, 4, 4, 4, 2, 1, 0][k];
            stoop = Some([0, 1, 2, 2, 1, 0, -1, -1][k]);
            a.pose = hands(3 + r, 2, 6 + r, 5);
            a.items.push(item("rake", 0, 9 + r, 8))
        }
        Gather => {
            let k = t % 6.0;
            if k < 3.2 {
                a.pose = Pose::Reach(true, 5, 7, 8, 7 + beat(3.0, 2) as i8);
                a.items.push(item("basket", 0, -9, 14))
            } else {
                // up, with a hand to the back
                stoop = Some(if k < 4.6 { -1 } else { 0 });
                a.pose = if side { hands(3, 6, 6, -2) } else { hands(-5, 6, 4, -2) };
                a.items.push(item("basket", 0, -9, 14))
            }
        }
        Feed => {
            let r = beat(1.5, 4);
            stoop = Some((r == 0) as i8);
            a.pose = if r == 0 { hands(3, 5, 9, 0) } else { hands(4, 4, 5, 4) };
            if r <= 1 {
                for i in 0..3 {
                    a.puffs.push(Puff { kind: Bit::Crumb, x: 11 + i * 3, y: 2, k: (t * 1.5 + i as f32 * 0.15) % 1.0 })
                }
            }
        }
        Read => {
            let turn = t % 7.0 > 6.5;
            a.pose = if side {
                hands(5, 3, if turn { 8 } else { 6 }, if turn { 1 } else { 3 })
            } else {
                hands(-4, 3, if turn { 1 } else { 4 }, if turn { 1 } else { 3 })
            };
            if dir != Dir::Up {
                a.items.push(item("book", turn as i32, if side { 7 } else { 0 }, 2))
            }
        }
        Knit => {
            let r = beat(4.0, 2);
            a.pose = if side { hands(5, 3 + r, 6, 4 - r) } else { hands(-3, 3 + r, 3, 4 - r) };
            if dir != Dir::Up {
                a.items.push(item("knit", r, if side { 7 } else { 0 }, 5))
            }
        }
        Paint => {
            let k = t % 6.0;
            let r = beat(4.0, 3);
            if side {
                // in close, then back for a look
                stoop = Some(if k < 4.0 { 1 } else { -1 });
                a.pose = if k < 4.0 { hands(4, 5, 9, r - 2) } else { hands(4, 5, 5, -3) };
                if k < 4.0 {
                    a.items.push(item("brush", 0, 11, r - 3))
                }
                a.items.push(Item { kind: "easel", f: 0, x: 18, y: 6, z: -1 })
            } else {
                a.pose = hands(-4, 5, 2 + r, 4);
                if dir != Dir::Up {
                    a.items.push(item("brush", 0, 5 + r, 1))
                }
            }
        }
        Carve => {
            let r = beat(5.0, 2);
            a.pose = if side { hands(6, 4, 7 + r, 1 + r) } else { hands(-2, 4, 3, 1 + r * 2) };
            if dir != Dir::Up {
                a.items.push(item("carving", 0, if side { 7 } else { 0 }, 5));
                a.puffs.push(Puff { kind: Bit::Chip, x: if side { 9 } else { 2 }, y: 6, k: (t * 2.0) % 1.0 })
            }
        }
        Skim => {
            let k = t % 5.0;
            stoop = Some(if k < 0.7 { -1 } else { (k < 1.3) as i8 * 2 });
            a.pose = if k < 0.7 {
                hands(4, 4, -6, 0)
            } else if k < 1.1 {
                hands(4, 4, 10, 1)
            } else {
                hands(3, 6, 5, 6)
            };
            if (1.0..2.6).contains(&k) {
                let j = k - 1.0;
                a.puffs.push(Puff { kind: Bit::Drop, x: 20 + (j * 26.0) as i32, y: 18, k: (j * 2.5) % 1.0 })
            }
        }
        Play => {
            let k = beat(5.0, 12);
            a.lift = if k < 6 { [0, 3, 5, 3, 0, 0][k as usize] } else { 0 };
            a.pose = if k < 5 {
                if side {
                    hands(6, -6, 7, -6)
                } else {
                    hands(-8, -6, 8, -6)
                }
            } else {
                a.pose
            }
        }
        Pray => {
            stoop = Some((t % 12.0 > 5.0) as i8);
            a.pose = if side { hands(5, 2, 5, 2) } else { hands(-1, 3, 1, 3) }
        }
        Spyglass => {
            if round(5.0, 3.0).is_some() {
                stoop = Some(side as i8);
                a.pose = if side { hands(8, -3, 6, -3) } else { hands(-2, -2, 3, -3) };
                if dir != Dir::Up {
                    a.items.push(item("spyglass", 0, if side { 11 } else { 2 }, if side { -5 } else { -4 }))
                }
            } else {
                a.pose = hands(3, 6, 5, 6)
            }
        }
    }
    if let (Some(n), Pose::Reach(false, lx, ly, rx, ry)) = (stoop, a.pose) {
        a.pose = Pose::Work(n, lx, ly, rx, ry);
        // what's in the hands goes where the shoulders go; what stands on the ground stays
        let ((x, y), _) = crate::chars::bend(a.dir, n);
        for it in a.items.iter_mut().filter(|i| !matches!(i.kind, "basket" | "stump" | "easel" | "kite" | "blanket")) {
            // raised, it goes over the shoulder rather than across the face
            if matches!(it.kind, "axe" | "pick" | "hammer") && it.f == 0 {
                if side {
                    it.x -= 5
                } else {
                    it.y -= 4
                }
                it.z = -behind
            }
            it.x += x;
            it.y += y
        }
        for p in a.puffs.iter_mut().filter(|p| p.kind != Bit::Steam) {
            p.x += x
        }
    }
    a
}

/// The things in `Act::items`.
pub fn tool(kind: &str, f: u8) -> Img {
    let ink = 0x3a2828;
    let wood = 0xa8703c;
    let dark = 0x7a4c2c;
    let steel = 0xc8d0d8;
    let p = |rows: &[&str], c: &[(char, u32)]| {
        let mut v = vec![('#', ink), ('w', wood), ('d', dark), ('s', steel), ('g', 0x8a94a0)];
        v.extend_from_slice(c);
        Img::text(rows, &v)
    };
    let turned = |im: Img, a: f32| im.rotated(a, 22);
    match kind {
        "mug" => p(
            if f == 1 {
                &["#####.", "#tttt#", "#tttt#", "#bbbb#", "#####."]
            } else {
                &["#ffff#..", "#tttt###", "#tbbt#.#", "#tbbt###", "######.."]
            },
            &[('t', 0xb4c4c4), ('b', 0x6c8488), ('f', 0xfff8e4)],
        ),
        "cards" => p(
            &[".##.##.##", "#pp#pp#pp", "#rp#pb#rp", "#pp#pp#pp", ".#pp#pp#.", "..#####.."],
            &[('p', 0xf8f0dc), ('r', 0xc84c40), ('b', 0x3a4a5a)],
        ),
        "ladder" => {
            let mut im = Img::new(13, 52);
            for x in [0, 10] {
                im.rect(x, 0, 3, 52, rgb(0x5c4028));
                im.rect(x + 1, 0, 1, 52, rgb(0xb88c58))
            }
            for k in 0..9 {
                im.rect(3, 3 + k * 5, 7, 2, rgb(0x5c4028));
                im.rect(3, 3 + k * 5, 7, 1, rgb(0xc89c68))
            }
            im
        }
        "flame" => p(
            if f == 0 { &[".y.", "yyo", ".o.", ".w."] } else { &["y..", ".yy", "oo.", ".w."] },
            &[('y', 0xffe890), ('o', 0xf0983c)],
        ),
        "letter" => p(&["#######", "#lpppl#", "#plplp#", "#pplpp#", "#######"], &[('p', 0xf8f0dc), ('l', 0xc8b088)]),
        "fork" => p(&["s.s", "sss", ".s.", ".w.", ".w."], &[]),
        "rag" => p(&[".####.", "#rrrr#", "#rqrq#", ".####."], &[('r', 0xe8dcc4), ('q', 0xb8d0c8)]),
        "ladle" => p(&["..w", "..w", "..w", "..w", ".w.", ".w.", "###", "#s#"], &[]),
        "hammer" => turned(
            p(&["#######", "#sgggg#", "#######", "..#w#..", "..#w#..", "..#w#..", "..#d#..", "..#d#..", "..###.."], &[]),
            [-0.5, 0.7, 1.5][f.min(2) as usize],
        ),
        "axe" => turned(
            p(
                &[
                    "..####.", ".#wssg#", ".#wsssg", ".#wssg#", ".#w###.", ".#w#...", ".#w#...", ".#w#...", ".#d#...", ".#d#...",
                    ".###...",
                ],
                &[],
            ),
            [-0.9, 0.6, 1.6][f.min(2) as usize],
        ),
        "pick" => turned(
            p(
                &[
                    "..#######..",
                    ".#sssssss#.",
                    "#sg##w##gs#",
                    "##..#w#..##",
                    "....#w#....",
                    "....#w#....",
                    "....#w#....",
                    "....#d#....",
                    "....###....",
                ],
                &[],
            ),
            [-0.8, 0.6, 1.5][f.min(2) as usize],
        ),
        "saw" => p(&["###............", "#d#############", "#d#gssssssssss#", "#d##s#s#s#s#s#.", "###............"], &[]),
        "stump" => {
            let mut im = Img::new(16, 12);
            im.ell(8.0, 8.0, 7.0, 3.4, rgb(0x6a4630));
            im.rect(1, 4, 14, 5, rgb(0x7a5238));
            im.ell(8.0, 4.0, 7.0, 3.0, rgb(0xd8b078));
            im.ell(8.0, 4.0, 4.0, 1.7, rgb(0xb88c58));
            im.outline();
            im
        }
        "quill" => p(&["..ff", ".ff.", ".f..", "#..."], &[('f', 0xf4ecdc)]),
        "pad" => p(&["#######", "#ppppp#", "#pllpp#", "#pplll#", "#######"], &[('p', 0xf4ecd4), ('l', 0x8a7a68)]),
        "pointer" => p(&["...#", "..w.", "..w.", ".w..", ".w..", "w...", "w..."], &[]),
        "watch" => {
            p(&["..#..", ".###.", "#yyy#", "#yfy#", ".###."], &[('y', 0xe0b048), ('f', if f == 0 { 0xfff8e0 } else { 0xf0a040 })])
        }
        "duster" => p(
            if f == 0 { &["..rrr", ".rqrr", "..rrq", ".w...", "w...."] } else { &["rrr..", "rrqr.", "qrr..", "..w..", "...w."] },
            &[('r', 0xc87858), ('q', 0xe8a888)],
        ),
        "broom" => p(
            &[
                "..#..", "..w..", "..w..", "..w..", "..w..", "..w..", "..w..", "..w..", "..w..", "..w..", "..w..", ".###.",
                "#yyy#", "#yhy#", "#yhy#", "#yhyy#", "#####.",
            ],
            &[('y', 0xd8b060), ('h', 0xb08840)],
        ),
        "rake" => p(
            &[
                "w........",
                ".w.......",
                "..w......",
                "..w......",
                "...w.....",
                "...w.....",
                "....w....",
                "....w....",
                ".....w...",
                ".....w...",
                "...#####.",
                "...#.#.#.",
            ],
            &[],
        ),
        "coil" => p(
            if f == 0 {
                &[".#####.", "#rrrrr#", "#r###r#", "#q#.#q#", "#r###r#", "#qrqrq#", ".#####."]
            } else {
                &[".#####.", "#rqrqr#", "#q###q#", "#r#.#r#", "#q###q#", "#rrrrr#", ".#####."]
            },
            &[('r', 0xd8bc88), ('q', 0xb89460)],
        ),
        "net" => {
            let mut im = Img::new(17, 11);
            for y in 0..11i32 {
                for x in 0..17i32 {
                    let sag = ((x - 8) as f32).abs() / 3.0;
                    if (y as f32) < 10.5 - sag && ((x + y) % 4 == 0 || (x - y).rem_euclid(4) == 0 || y == 0) {
                        im.set(x, y, rgb(if y == 0 { 0xc89c60 } else { 0x8aa8a0 }))
                    }
                }
            }
            im
        }
        "rod" => {
            let mut im = Img::new(24, 26);
            im.line(0, 10, 21, 0, rgb(0x8a5a34));
            im.line(0, 11, 9, 7, rgb(wood));
            im.line(21, 0, 22, 21, rgb(0xd8dce0) & 0x90ff_ffff);
            im.rect(21, 22, 3, 2, rgb(0xd85040));
            im.rect(21, 24, 3, 1, rgb(0xf8f0e0));
            im
        }
        "rodup" => {
            let mut im = Img::new(8, 26);
            im.line(1, 25, 5, 0, rgb(0x8a5a34));
            im.line(1, 25, 2, 16, rgb(wood));
            im
        }
        "roddown" => {
            let mut im = Img::new(8, 30);
            im.line(1, 0, 5, 14, rgb(0x8a5a34));
            im.line(5, 14, 5, 26, rgb(0xd8dce0) & 0x90ff_ffff);
            im.rect(4, 26, 3, 2, rgb(0xd85040));
            im
        }
        "can" => {
            let im = p(
                &[
                    "....###.....",
                    "...#...#...#",
                    "..#######.#s",
                    ".#ccccccc#s#",
                    ".#cbbbbbcs#.",
                    ".#cbbbbbb#..",
                    ".#bbbbbbb#..",
                    "..#######...",
                ],
                &[('c', 0x8cb0a8), ('b', 0x64908a)],
            );
            if f == 1 {
                im.rotated(0.45, 14)
            } else {
                im
            }
        }
        "basket" => p(
            &["...#####...", "..#.....#..", ".#########.", "#wywgwywrw#", "#dwdwdwdwd#", "#wdwdwdwdw#", ".#########."],
            &[('y', 0xe8c050), ('g', 0x68a050), ('r', 0xc85848)],
        ),
        "book" => p(
            if f == 0 {
                &["#####.#####", "#ppp###ppp#", "#plp#p#plp#", "#ppp#p#ppp#", "#rrrrrrrrr#", ".#########."]
            } else {
                &["#####.##...", "#ppp##pp#..", "#plp#ppl#..", "#ppp#ppp##.", "#rrrrrrrrr#", ".#########."]
            },
            &[('p', 0xf8f0d8), ('l', 0xa89880), ('r', 0x9a4c40)],
        ),
        "knit" => p(
            if f == 0 {
                &["s.......s", ".s.....s.", "..s###s..", "..#kjk#..", "..#jkj#..", "..#kjk#..", "...###.#o", "......o.."]
            } else {
                &[".s.....s.", "..s...s..", "..#s#s#..", "..#jkj#..", "..#kjk#..", "..#jkj#..", "...###.#o", ".......o."]
            },
            &[('k', 0xc87a78), ('j', 0xe8b8a8), ('o', 0xc87a78)],
        ),
        "brush" => p(&["..c", ".s.", "w..", "w.."], &[('c', 0x4a8aa8)]),
        "easel" => {
            let mut im = Img::new(18, 32);
            im.line(4, 4, 1, 31, rgb(dark));
            im.line(13, 4, 16, 31, rgb(dark));
            im.line(9, 2, 9, 28, rgb(wood));
            im.rect(1, 6, 16, 14, rgb(ink));
            im.rect(2, 7, 14, 12, rgb(0xf4ecd8));
            im.rect(3, 8, 12, 5, rgb(0xa8ccd4));
            im.rect(3, 13, 12, 5, rgb(0x4c88a0));
            im.rect(5, 14, 4, 1, rgb(0xd8ecec));
            im.rect(10, 16, 3, 1, rgb(0xd8ecec));
            im.rect(9, 10, 3, 3, rgb(0xf0e0b8));
            im.rect(1, 20, 16, 2, rgb(wood));
            im
        }
        "carving" => p(
            &[".##.##.", "#wwwww#", "#wowow#", "#wwyww#", ".#www#.", ".#wdw#.", "..###.."],
            &[('w', 0xc89058), ('o', 0x3a2828), ('y', 0xe0b048)],
        ),
        "spyglass" => p(&["##########", "#yddd#ddds", "##########"], &[('y', 0xe0b048)]),
        "reedpipe" => p(&["#######", "#ydydy#", "#ydyd#.", "#ydy#..", ".###..."], &[('y', 0xdcc080), ('d', 0xa88448)]),
        "lute" => p(
            &[
                "............#dd#",
                "...........#d#..",
                "..........#w#...",
                "..####...#w#....",
                ".#wwww##w#......",
                "#wwwwwww#.......",
                "#ww##www#.......",
                "#ww##www#.......",
                "#swwwwww#.......",
                ".#wwwww#........",
                "..#####.........",
            ],
            &[('w', 0xc88a48), ('s', 0xe8b878)],
        ),
        "squeezebox" => {
            let k = f as i32 * 2;
            let w = 12 + k;
            let mut im = Img::new(w, 10);
            im.rect(0, 0, w, 10, rgb(ink));
            for x in 4..w - 4 {
                im.rect(x, 1, 1, 8, rgb(if x % 2 == 0 { 0xe8d8b8 } else { 0xb84c40 }))
            }
            for x in [1, w - 4] {
                im.rect(x, 1, 3, 8, rgb(0x9a3c38));
                im.rect(x + 1, 2, 1, 1, rgb(0xf0c850));
                im.rect(x + 1, 4, 1, 1, rgb(0xf0c850));
                im.rect(x + 1, 6, 1, 1, rgb(0xf0c850))
            }
            im
        }
        "umbrella" => {
            let c = [0xb85c4c, 0x4c8078, 0xd0a048, 0x5c7898][f as usize % 4];
            let r = ramp(c);
            let mut im = Img::new(26, 34);
            im.rect(12, 10, 2, 22, rgb(dark));
            im.rect(12, 32, 4, 1, rgb(dark));
            for y in 0..11 {
                let w = (((1.0 - ((10 - y) as f32 / 11.0).powi(2)).sqrt()) * 12.5) as i32;
                for x in 13 - w..13 + w {
                    let rib = ((x - 13) * 12 / w.max(1) + 24) / 6;
                    im.set(x, y + 1, if rib % 2 == 0 { r[3] } else { r[2] })
                }
            }
            for x in 0..26 {
                if (x + 1) % 6 < 2 {
                    im.set(x, 11, 0)
                }
            }
            im.rect(12, 0, 2, 2, rgb(dark));
            im.outline();
            im
        }
        "kite" => {
            let mut im = Img::new(30, 60);
            im.line(9, 16, 1, 59, rgb(0xd8dce0) & 0x80ff_ffff);
            im.poly(&[(17.0, 1.0), (25.0, 10.0), (12.0, 22.0), (8.0, 8.0)], rgb(0xc85848));
            im.poly(&[(17.0, 1.0), (25.0, 10.0), (16.0, 11.0)], rgb(0xe8b850));
            im.line(17, 1, 12, 22, rgb(0x7a3c34));
            im.line(8, 8, 25, 10, rgb(0x7a3c34));
            for (x, y) in [(10, 26), (13, 31), (9, 36)] {
                im.rect(x, y, 4, 2, rgb(0xe8b850))
            }
            im
        }
        "blanket" => {
            let mut im = Img::new(44, 26);
            for y in 0..26 {
                for x in 0..44 {
                    let (u, v) = (x / 5 % 2, y / 5 % 2);
                    im.set(x, y, rgb([[0xf0e4d0, 0xd08878], [0xd08878, 0xb85c50]][v as usize][u as usize]))
                }
            }
            for x in (0..44).step_by(3) {
                im.set(x, 0, 0);
                im.set(x, 25, 0)
            }
            im.ell(22.0, 9.0, 5.0, 2.6, rgb(0xf8f0e0));
            im.ell(22.0, 8.0, 3.4, 1.8, rgb(0xd89848));
            im.rect(12, 14, 9, 6, rgb(0x8a5a34));
            im.rect(12, 14, 9, 1, rgb(0xc08850));
            im.rect(28, 15, 3, 5, rgb(0xb4c4c4));
            im.rect(28, 15, 3, 1, rgb(0xfff8e4));
            im
        }
        "plate" => {
            let c = [0xd89048, 0x88a850, 0xc86048, 0xe0c068][f as usize % 4];
            let mut im = Img::new(10, 7);
            im.ell(5.0, 3.8, 5.0, 2.8, rgb(0xb8a890));
            im.ell(5.0, 3.2, 4.6, 2.5, rgb(0xf8f0e0));
            im.ell(5.0, 2.8, 2.9, 1.7, rgb(c));
            im.set(4, 2, tone(rgb(c), 1.5));
            im
        }
        _ => Img::new(1, 1),
    }
}
