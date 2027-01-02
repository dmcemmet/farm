//! Morwen o' the Hush. Born with two souls: one of them left, and this is the other. An owl's eyes and feathers, two rows
//! of teeth, and arms that are much too long. She is drawn from joints, so that every mood is a movement and not a picture.
use crate::canvas::*;
use std::f32::consts::{PI, TAU};

/// Every picture is this big, with her feet near the bottom of it.
pub const SIZE: i32 = 120;
/// How many pictures there are of each mood.
pub const FRAMES: u32 = 8;
/// What she can be doing, as far as her picture is concerned.
pub const MOODS: [&str; 17] = [
    "heap", "rise", "idle", "twist", "prowl", "coil", "pounce", "raise", "rake", "spread", "loose", "scream", "leap", "dive",
    "feed", "reel", "pant",
];

const DOWN: u32 = 0x74604e;
const BAR: u32 = 0xc4ac8c;
const TIP: u32 = 0x33282a;
const PALE: u32 = 0xb8b2a6;
const CLAW: u32 = 0x2c2424;
/// Where the floor is.
const FLOOR: f32 = 115.0;

/// Where everything is. Lengths are in pixels; hands are measured from the shoulder on their own side, outwards and down.
#[derive(Clone, Copy)]
struct Rig {
    /// How far the hips and then the shoulders are above the floor.
    hip: f32,
    chest: f32,
    /// The shoulders and the head, pushed to one side.
    lean: f32,
    head: (f32, f32),
    /// The head, turned on its neck.
    tip: f32,
    /// From shut to unhinged.
    jaw: f32,
    /// Shut eyes, and then wide ones.
    eye: f32,
    /// Elbow and hand, left and right.
    arm: [(f32, f32, f32, f32); 2],
    /// Claws drawn in, or spread.
    grip: f32,
    /// The feathers on her back: lying flat, or out like wings.
    wing: f32,
    /// How far apart her feet are, and how high each is lifted.
    feet: (f32, f32, f32),
    /// The mane, standing up.
    hackle: f32,
}
const STAND: Rig = Rig {
    hip: 36.0,
    chest: 58.0,
    lean: 0.0,
    head: (0.0, 15.0),
    tip: 0.0,
    jaw: 0.15,
    eye: 0.7,
    arm: [(15.0, 9.0, 17.0, 33.0), (15.0, 9.0, 17.0, 33.0)],
    grip: 0.45,
    wing: 0.1,
    feet: (9.0, 0.0, 0.0),
    hackle: 0.3,
};

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
impl Rig {
    fn to(self, o: Rig, t: f32) -> Rig {
        let t = t.clamp(0.0, 1.0);
        let t = t * t * (3.0 - 2.0 * t);
        let arm = |i: usize| {
            let (a, b) = (self.arm[i], o.arm[i]);
            (lerp(a.0, b.0, t), lerp(a.1, b.1, t), lerp(a.2, b.2, t), lerp(a.3, b.3, t))
        };
        Rig {
            hip: lerp(self.hip, o.hip, t),
            chest: lerp(self.chest, o.chest, t),
            lean: lerp(self.lean, o.lean, t),
            head: (lerp(self.head.0, o.head.0, t), lerp(self.head.1, o.head.1, t)),
            tip: lerp(self.tip, o.tip, t),
            jaw: lerp(self.jaw, o.jaw, t),
            eye: lerp(self.eye, o.eye, t),
            arm: [arm(0), arm(1)],
            grip: lerp(self.grip, o.grip, t),
            wing: lerp(self.wing, o.wing, t),
            feet: (lerp(self.feet.0, o.feet.0, t), lerp(self.feet.1, o.feet.1, t), lerp(self.feet.2, o.feet.2, t)),
            hackle: lerp(self.hackle, o.hackle, t),
        }
    }
}

/// How she holds herself, `u` of the way through a mood.
fn pose(mood: &str, u: f32) -> Rig {
    let a = u * TAU;
    let both = |x: (f32, f32, f32, f32)| [x, x];
    let heap = Rig {
        hip: 12.0,
        chest: 20.0,
        head: (3.0, 3.0),
        tip: 0.5,
        jaw: 0.0,
        eye: 0.0,
        arm: [(13.0, 7.0, 20.0, 14.0), (12.0, 8.0, 18.0, 15.0)],
        grip: 0.1,
        wing: 0.0,
        feet: (11.0, 0.0, 0.0),
        hackle: 0.0,
        ..STAND
    };
    let coil = Rig {
        hip: 24.0,
        chest: 36.0,
        head: (0.0, 9.0),
        jaw: 0.35,
        eye: 1.0,
        arm: both((20.0, -3.0, 21.0, 27.0)),
        grip: 0.9,
        wing: 0.35,
        feet: (14.0, 0.0, 0.0),
        hackle: 0.8,
        ..STAND
    };
    let raised = Rig {
        lean: -6.0,
        chest: 60.0,
        head: (-2.0, 14.0),
        jaw: 0.6,
        eye: 1.0,
        arm: [(16.0, 8.0, 19.0, 28.0), (14.0, -11.0, 22.0, -27.0)],
        grip: 1.0,
        wing: 0.5,
        feet: (11.0, 0.0, 0.0),
        hackle: 0.8,
        ..STAND
    };
    let raked = Rig {
        lean: 9.0,
        chest: 50.0,
        head: (-4.0, 12.0),
        jaw: 1.0,
        eye: 1.0,
        arm: [(13.0, -12.0, 23.0, -23.0), (3.0, 13.0, -14.0, 29.0)],
        grip: 1.0,
        wing: 0.7,
        feet: (14.0, 0.0, 0.0),
        hackle: 1.0,
        ..STAND
    };
    let wide = Rig {
        hip: 38.0,
        chest: 61.0,
        jaw: 0.3,
        eye: 1.0,
        arm: both((18.0, -6.0, 31.0, -17.0)),
        grip: 1.0,
        wing: 1.0,
        hackle: 1.0,
        ..STAND
    };
    match mood {
        "heap" => Rig { chest: 20.0 + a.sin() * 0.8, hackle: 0.1 + 0.1 * (a * 2.0).sin(), ..heap },
        // the back comes up first, and the head a good while after
        "rise" => {
            let bent = Rig { hip: 34.0, chest: 50.0, head: (0.0, 2.0), wing: 0.5, grip: 0.3, ..heap };
            if u < 0.5 {
                heap.to(bent, u * 2.0)
            } else {
                bent.to(Rig { eye: 1.0, hackle: 0.8, ..STAND }, u * 2.0 - 1.0)
            }
        }
        "twist" => Rig { tip: (a * 0.5).sin() * 2.9, eye: 1.0, jaw: 0.3, chest: 57.0, hackle: 0.6, ..STAND },
        "prowl" => {
            let s = a.sin();
            Rig {
                hip: 32.0 + (a * 2.0).cos() * 1.3,
                chest: 50.0 + (a * 2.0).cos() * 1.6,
                lean: s * 3.0,
                head: (-s * 2.0, 12.0),
                tip: s * 0.12,
                jaw: 0.3,
                eye: 0.9,
                arm: [
                    (18.0, 5.0 + s * 3.0, 19.0 - s * 2.0, 33.0 + s * 4.0),
                    (18.0, 5.0 - s * 3.0, 19.0 + s * 2.0, 33.0 - s * 4.0),
                ],
                grip: 0.7,
                wing: 0.22,
                feet: (10.0, s.max(0.0) * 6.0, (-s).max(0.0) * 6.0),
                hackle: 0.5,
            }
        }
        "coil" => STAND.to(coil, u * 1.4),
        "pounce" => Rig {
            hip: 30.0,
            chest: 42.0,
            head: (0.0, 9.0),
            jaw: 1.0,
            arm: both((17.0, -4.0 + a.sin() * 2.0, 24.0, 15.0 + a.sin() * 3.0)),
            grip: 1.0,
            wing: 0.85,
            feet: (13.0, 8.0, 4.0),
            hackle: 1.0,
            ..coil
        },
        "raise" => STAND.to(raised, u * 1.3),
        "rake" => raised.to(raked, u * 1.8),
        "spread" => STAND.to(wide, u * 1.2),
        "loose" => wide.to(Rig { chest: 52.0, jaw: 0.9, wing: 0.25, arm: both((12.0, 9.0, 7.0, 27.0)), ..wide }, u * 2.2),
        "scream" => {
            let j = (a * 3.0).sin();
            Rig {
                chest: 60.0 + j * 0.8,
                head: (j * 0.8, 17.0),
                tip: j * 0.07,
                jaw: 1.35,
                arm: both((19.0, 4.0, 30.0, 18.0 + j)),
                wing: 0.8 + j * 0.06,
                ..wide
            }
        }
        "leap" => {
            let up = Rig { hip: 42.0, chest: 64.0, feet: (7.0, 16.0, 12.0), arm: both((20.0, -8.0, 34.0, -4.0)), ..wide };
            coil.to(up, u * 2.0)
        }
        "dive" => Rig {
            hip: 46.0,
            chest: 46.0,
            head: (0.0, 6.0),
            jaw: 1.0,
            arm: both((13.0, 9.0, 11.0, 37.0)),
            wing: 0.9 + a.sin() * 0.1,
            feet: (9.0, 30.0, 27.0),
            ..wide
        },
        // on her knees, putting it in with both hands
        "feed" => {
            let s = (a * 2.0).sin() * 0.5 + 0.5;
            Rig {
                hip: 17.0,
                chest: 34.0,
                head: (0.0, 9.0 - s * 2.0),
                jaw: 0.2 + s * 0.8,
                eye: 0.35,
                arm: both((15.0, 9.0 - s * 2.0, -5.0, 9.0 - s * 12.0)),
                grip: 0.1,
                wing: 0.3 + s * 0.1,
                feet: (13.0, 0.0, 0.0),
                hackle: 0.3,
                ..STAND
            }
        }
        "reel" => Rig {
            lean: a.sin() * 5.0,
            hip: 33.0,
            chest: 52.0,
            head: (a.sin() * 5.0, 11.0),
            tip: a.sin() * 0.55,
            jaw: 0.8,
            eye: 0.2,
            arm: [(17.0, 3.0, 24.0 + a.cos() * 3.0, 17.0), (17.0, 4.0, 6.0, 3.0 + a.sin() * 3.0)],
            grip: 0.2,
            wing: 0.45,
            ..STAND
        },
        // leaning on her knuckles to get her breath
        "pant" => {
            let b = a.sin();
            Rig {
                hip: 27.0,
                chest: 37.0 + b * 1.8,
                head: (0.0, 8.0 + b * 0.6),
                jaw: 0.55 + b * 0.2,
                eye: 0.5,
                arm: both((17.0, 6.0, 15.0, 34.0 + b * 1.8)),
                grip: 0.05,
                wing: 0.12,
                feet: (13.0, 0.0, 0.0),
                hackle: 0.15,
                ..STAND
            }
        }
        _ => {
            // standing, with her head a little on one side, as an owl has it
            let b = a.sin();
            Rig {
                chest: 58.0 + b * 1.1,
                head: (0.0, 15.0 + b * 0.5),
                tip: (a + 1.0).sin() * 0.22,
                eye: if u > 0.8 && u < 0.9 { 0.0 } else { 0.8 },
                wing: 0.1 + b * 0.03,
                arm: [(15.0, 9.0, 17.0, 33.0 + b), (15.0, 9.0, 17.0, 33.0 - b)],
                ..STAND
            }
        }
    }
}

/// A feather from its root to its tip, barred like an owl's and split down the middle.
fn feather(im: &mut Img, from: (f32, f32), to: (f32, f32), w: f32, shade: f32) {
    let (dx, dy) = (to.0 - from.0, to.1 - from.1);
    let l = (dx * dx + dy * dy).sqrt().max(1.0);
    let (nx, ny) = (-dy / l, dx / l);
    let n = (l * 1.6) as i32 + 1;
    let (down, bar) = (rgb(DOWN), rgb(BAR));
    let c = [tone(down, shade - 0.7), tone(down, shade), tone(down, shade + 0.7)];
    let b = [tone(bar, shade - 1.1), tone(bar, shade - 0.4), tone(bar, shade)];
    for i in 0..=n {
        let u = i as f32 / n as f32;
        let half = w * (1.0 - u.powi(3)) * (0.55 + 0.45 * (u * 5.0).min(1.0));
        let (x, y) = (from.0 + dx * u, from.1 + dy * u);
        let k = (half * 2.0).ceil() as i32;
        for q in -k..=k {
            let v = q as f32 * 0.5;
            let side = if v < -0.4 {
                2
            } else if v > 0.6 {
                0
            } else {
                1
            };
            let col = match (u * 11.0) as i32 {
                10.. => rgb(TIP),
                3 | 6 | 8 if q.abs() < k => b[side],
                _ => c[side],
            };
            im.set((x + nx * v) as i32, (y + ny * v) as i32, col)
        }
    }
}

/// An arm or a leg: thick at the top, a knob at the joint, and sinew down one side.
fn limb(im: &mut Img, a: (f32, f32), b: (f32, f32), c: (f32, f32), w: (f32, f32), s: &[u32; 5], d: usize) {
    for (p, q, r0, r1) in [(a, b, w.0, w.1), (b, c, w.1, w.1 * 0.75)] {
        for i in 0..=14 {
            let u = i as f32 / 14.0;
            let r = lerp(r0, r1, u) + (u * PI).sin() * 0.5;
            let (x, y) = (lerp(p.0, q.0, u), lerp(p.1, q.1, u));
            im.ell(x, y, r, r, s[d]);
            im.ell(x - r * 0.35, y - r * 0.2, r * 0.45, r * 0.6, s[d + 1])
        }
        im.line((p.0 + r0 * 0.5) as i32, (p.1 + 2.0) as i32, (q.0 + r1 * 0.5) as i32, (q.1 - 1.0) as i32, s[d - 1])
    }
    im.ell(b.0, b.1, w.1 + 0.9, w.1 + 0.7, s[d]);
    im.set(b.0 as i32, b.1 as i32 - 1, s[d + 1])
}

pub fn strzyga(mood: &str, f: u32) -> Img {
    let u = part(mood, f);
    draw(&pose(mood, u), u * TAU)
}
/// Where her eyes are in that picture.
pub fn eyes(mood: &str, f: u32) -> (i32, i32) {
    let g = pose(mood, part(mood, f));
    ((SIZE as f32 / 2.0 + g.lean + g.head.0) as i32, (FLOOR - g.chest - g.head.1) as i32 + 1)
}
fn part(mood: &str, f: u32) -> f32 {
    let cycle = matches!(mood, "heap" | "idle" | "prowl" | "pounce" | "scream" | "dive" | "feed" | "reel" | "pant");
    f as f32 / if cycle { FRAMES as f32 } else { (FRAMES - 1) as f32 }
}

/// Draws her as the rig stands, `t` seconds on.
fn draw(g: &Rig, t: f32) -> Img {
    let mut im = Img::new(SIZE, SIZE);
    let s = ramp(PALE);
    let mid = SIZE as f32 / 2.0;
    let (hx, hy) = (mid, FLOOR - g.hip);
    let (sx, sy) = (mid + g.lean, FLOOR - g.chest);
    let (nx, ny) = (sx + g.head.0, sy - g.head.1);
    // her back: long quills below, and short ones over their roots
    for row in 0..2 {
        for i in 0..9 {
            for k in [-1.0f32, 1.0] {
                let q = i as f32 / 8.0;
                let shut = 0.18 + q * 0.42;
                let open = -0.75 + q * 1.9;
                let a = PI / 2.0 - k * (PI / 2.0 - lerp(PI / 2.0 - shut, open, g.wing)) + (t + i as f32 * 0.8).sin() * 0.035;
                let len = (if row == 0 { 37.0 } else { 23.0 }) * lerp(0.85, 1.05 - q * 0.25, g.wing);
                let root = (sx + k * (4.0 + q * 3.0), sy + 1.0 + q * 7.0);
                let to = (root.0 + a.cos() * len, (root.1 + a.sin() * len).min(FLOOR - 1.0));
                let shade =
                    if row == 0 { -1.5 } else { -0.8 } + if i % 2 == 0 { 0.3 } else { 0.0 } + if k > 0.0 { -0.3 } else { 0.0 };
                feather(&mut im, root, to, 2.3, shade)
            }
        }
    }
    // legs, bent the wrong way, and what she stands on
    for (k, lift) in [(-1.0f32, g.feet.1), (1.0, g.feet.2)] {
        let d = if k < 0.0 { 2 } else { 1 };
        let foot = (mid + k * g.feet.0, FLOOR - 2.0 - lift);
        let knee = (mid + k * (g.feet.0 + 3.0), lerp(hy, foot.1, 0.42));
        let hock = (mid + k * (g.feet.0 - 3.0), lerp(hy, foot.1, 0.78));
        limb(&mut im, (hx + k * 5.0, hy), knee, hock, (4.2, 2.3), &s, d);
        im.thick(hock.0, hock.1, foot.0, foot.1, 1.6, s[d]);
        // a few small feathers at the knee
        for q in 0..3 {
            let q = q as f32;
            feather(&mut im, (knee.0 + k, knee.1 - 2.0 + q * 2.0), (knee.0 + k * 5.0, knee.1 + 4.0 + q * 2.0), 1.2, -0.3)
        }
        for q in [-5.0f32, -1.5, 2.5, 5.5] {
            im.thick(foot.0, foot.1, foot.0 + q, foot.1 + 1.6, 1.0, s[d - 1]);
            im.rect((foot.0 + q) as i32, foot.1 as i32 + 1, 1, 3, rgb(CLAW))
        }
    }
    // a starved body
    let deep = mix(s[0], rgb(0x4a2c2c), 0.4);
    let tall = hy - sy;
    let n = tall.max(4.0) as i32;
    for i in 0..=n {
        let q = i as f32 / n as f32;
        let w = if q < 0.45 { lerp(12.0, 9.5, q / 0.45) } else { lerp(6.0, 7.5, (q - 0.45) / 0.55) };
        let x = lerp(sx, hx, q);
        for px in -w as i32..=w as i32 {
            let v = px as f32 / w;
            let lit = 0.3 - v * 1.3 - if q > 0.45 { 0.8 } else { 0.0 };
            im.set((x + px as f32) as i32, (sy + q * tall) as i32, tone(rgb(PALE), lit))
        }
    }
    let at = |q: f32| (lerp(sx, hx, q), sy + q * tall);
    for r in 0..5 {
        let (x, y) = at(0.1 + r as f32 * 0.09);
        let w = 10 - r;
        for k in [-1i32, 1] {
            for j in 2..w {
                let drop = (j * j) as f32 * 0.035;
                im.set(x as i32 + k * j, (y + drop) as i32, if k < 0 { s[1] } else { s[0] });
                if k < 0 {
                    im.set(x as i32 + k * j, (y + drop) as i32 - 1, s[4])
                }
            }
        }
    }
    let ((x0, y0), (x1, y1)) = (at(0.03), at(0.55));
    im.line(x0 as i32, y0 as i32, x1 as i32, y1 as i32, s[1]);
    // collar bones, and an old wound that never shut
    for k in [-1i32, 1] {
        im.line(sx as i32 + k * 2, sy as i32 + 2, sx as i32 + k * 11, sy as i32, s[4])
    }
    let (x, y) = at(0.62);
    im.line(x as i32 - 3, y as i32, x as i32 + 3, y as i32 + 3, deep);
    // what is left of what she was buried in
    let waist = at(0.78);
    for px in -11..12i32 {
        let hem = waist.1 + 19.0 + (hash(px / 2, 3, 41) % 11) as f32 - px.abs() as f32 * 0.5 + (t + px as f32 * 0.5).sin() * 1.5;
        if hash(px, 5, 7) % 9 == 0 {
            continue;
        }
        for y in waist.1 as i32 + (px.abs() > 8) as i32..(hem.min(FLOOR - 2.0)) as i32 {
            let q = (y as f32 - waist.1) / 24.0;
            let fold = (px as f32 * 1.1 + q * 1.5).sin();
            let x = waist.0 + px as f32 * (0.82 + q * 0.35) + (t + q * 2.0).sin() * q * 1.4;
            let stain = noise(px as f32 * 0.3, y as f32 * 0.25, 12) * 1.2 - 0.9;
            im.set(x as i32, y, tone(rgb(0x6e645c), fold * 0.8 - q * 0.9 + stain - px as f32 * 0.03))
        }
    }
    for k in -9..10i32 {
        im.set(waist.0 as i32 + k, waist.1 as i32 + (k * k / 50), rgb(0x3c302a));
        im.set(waist.0 as i32 + k, waist.1 as i32 + 1 + (k * k / 50), rgb(if k % 3 == 0 { 0x8a7450 } else { 0x54443a }))
    }
    // keys of the houses whose secrets she had, hanging from it
    for (k, l) in [(-6, 6), (-4, 8), (5, 7)] {
        let (x, y) = (waist.0 as i32 + k, waist.1 as i32 + 2);
        im.rect(x, y, 1, l, rgb(0x8c7c60));
        im.rect(x - 1, y + l, 3, 2, rgb(0xb09a68))
    }
    // arms, and the feathers on them that never made a wing
    for (i, k) in [(0, -1.0f32), (1, 1.0)] {
        let d = if k < 0.0 { 3 } else { 2 };
        let a = g.arm[i];
        let top = (sx + k * 11.0, sy + 2.0);
        let (e, h) = ((top.0 + k * a.0, top.1 + a.1), (top.0 + k * a.2, (top.1 + a.3).min(FLOOR - 4.0)));
        for (p, q, n) in [(top, e, 4), (e, h, 6)] {
            for j in 0..n {
                let v = (j as f32 + 0.4) / n as f32;
                let (x, y) = (lerp(p.0, q.0, v), lerp(p.1, q.1, v));
                let hang = 11.0 - v * 2.0 + g.wing * 3.0;
                let out = 2.5 + g.wing * 4.0;
                feather(&mut im, (x, y), (x + k * out, (y + hang).min(FLOOR - 1.0)), 1.7, if j % 2 == 0 { -0.6 } else { 0.1 })
            }
        }
        limb(&mut im, top, e, h, (3.3, 2.0), &s, d);
        // a hand as long as a forearm
        let (ux, uy) = {
            let (x, y) = (h.0 - e.0, h.1 - e.1);
            let l = (x * x + y * y).sqrt().max(1.0);
            (x / l, y / l)
        };
        im.ell(h.0, h.1, 3.1, 2.7, s[d]);
        for q in 0..4 {
            let v = (q as f32 - 1.5) * lerp(0.16, 0.42, g.grip);
            let (cx, cy) = (ux * v.cos() - uy * v.sin(), ux * v.sin() + uy * v.cos());
            let bend = (1.0 - g.grip) * k * -3.0;
            let (p, q) = ((h.0 + cx * 6.5, h.1 + cy * 6.5), (h.0 + cx * 14.0 + bend, h.1 + cy * 14.0));
            im.thick(h.0 + cx * 2.0, h.1 + cy * 2.0, p.0, p.1, 0.9, s[d]);
            im.set(p.0 as i32, p.1 as i32, s[d + 1]);
            im.thick(p.0, p.1, q.0, q.1.min(FLOOR), 0.5, rgb(CLAW));
            im.set(lerp(p.0, q.0, 0.5) as i32, lerp(p.1, q.1, 0.5).min(FLOOR) as i32, rgb(0x8c8078))
        }
    }
    head(&mut im, g, t, (nx, ny), (sx, sy), &s);
    im.outline();
    im
}

/// The head is drawn upright and then turned, as far round as an owl's will go.
fn head(im: &mut Img, g: &Rig, t: f32, at: (f32, f32), neck: (f32, f32), s: &[u32; 5]) {
    // neck, all cords
    im.thick(neck.0, neck.1 + 1.0, at.0, at.1 + 6.0, 4.0, s[1]);
    im.line(neck.0 as i32 - 2, neck.1 as i32, at.0 as i32 - 2, at.1 as i32 + 6, s[3]);
    const H: i32 = 66;
    let mut hd = Img::new(H, H);
    let (c, y0) = (H as f32 / 2.0, H as f32 / 2.0 - 3.0);
    let gape = (g.jaw * 11.0) as i32;
    // the mane stands up when she is angry
    for ring in 0..3 {
        let n = [19, 17, 13][ring];
        for i in 0..n {
            let q = i as f32 / (n - 1) as f32;
            let a = PI * (0.86 + q * 1.28);
            let r = [21.0, 17.0, 13.0][ring] * lerp(0.84, 1.1, g.hackle) + (hash(i, ring as i32, 3) % 4) as f32;
            let w = (t + i as f32 * 1.3).sin() * 0.05;
            let (x, y) = ((a + w).cos(), (a + w).sin());
            let droop = (1.0 - g.hackle) * 4.0 * x.abs();
            let shade = [-1.1, -0.3, 0.4][ring] - x * 0.35 + (i % 2) as f32 * 0.25;
            feather(&mut hd, (c + x * 6.0, y0 + y * 5.0), (c + x * r, y0 + y * r * 0.84 + droop), 2.2, shade)
        }
    }
    for k in [-1.0f32, 1.0] {
        // locks down both sides, lank and grey among the feathers
        for q in 0..5 {
            let v = q as f32;
            let to = (c + k * (14.5 - v * 1.6), y0 + 17.0 + v * 1.8 + (t + v).sin());
            feather(&mut hd, (c + k * (9.5 - v * 0.3), y0 + 1.0 + v), to, 1.6, 0.3 - v * 0.35);
            hd.line((c + k * (10.0 - v * 0.5)) as i32, y0 as i32 + 3, (to.0 - k * 1.5) as i32, to.1 as i32 + 2, rgb(0x8c8580))
        }
        // tufts
        let up = lerp(9.0, 17.0, g.hackle);
        feather(&mut hd, (c + k * 6.0, y0 - 6.0), (c + k * 13.5, y0 - up), 2.4, 0.5);
        feather(&mut hd, (c + k * 7.5, y0 - 5.0), (c + k * 16.0, y0 - up + 4.0), 1.7, -0.5)
    }
    // the jaw hangs below the rest of it
    let chin = y0 + 11.0 + gape as f32;
    hd.poly(&[(c - 8.0, y0 + 5.0), (c + 8.0, y0 + 5.0), (c + 4.0, chin), (c, chin + 1.5), (c - 4.0, chin)], s[2]);
    hd.poly(&[(c - 8.0, y0 + 5.0), (c - 4.0, y0 + 5.0), (c - 2.0, chin), (c - 4.0, chin)], s[3]);
    // a face shaped like a heart
    for k in [-1.0f32, 1.0] {
        let d = if k < 0.0 { 0.9 } else { 0.1 };
        hd.ell_with(c + k * 4.7, y0 + 0.5, 6.4, 7.8, |x, y, _, _| tone(rgb(PALE), d - (x * x + y * y) * 1.5))
    }
    for i in 0..9 {
        // small feathers round the edge of it
        let a = PI * (0.1 + i as f32 / 8.0 * 0.8) + PI;
        let (x, y) = (c + a.cos() * 11.0, y0 + a.sin() * 8.0);
        hd.line(
            x as i32,
            y as i32,
            (c + a.cos() * 8.5) as i32,
            (y0 + a.sin() * 5.5) as i32,
            rgb(if i % 2 == 0 { BAR } else { DOWN }),
        )
    }
    hd.poly(&[(c - 2.5, y0 - 7.0), (c + 2.5, y0 - 7.0), (c, y0 + 0.5)], rgb(DOWN));
    hd.line(c as i32, y0 as i32 - 6, c as i32, y0 as i32 - 1, rgb(BAR));
    let dark = rgb(0x231819);
    for k in [-1.0f32, 1.0] {
        let x = c + k * 4.9;
        // sunk a long way in, with cracks running out of them
        hd.ell(x, y0 + 1.0, 4.5, 4.1, mix(s[0], dark, 0.5));
        hd.ell(x, y0 + 1.0, 3.7, 3.4, dark);
        hd.line(x as i32, y0 as i32 + 5, (x + k * 1.5) as i32, y0 as i32 + 9, mix(s[1], dark, 0.5));
        hd.line(x as i32 - 1, y0 as i32 + 4, x as i32 - 2, y0 as i32 + 7, mix(s[1], dark, 0.35));
        if g.eye < 0.1 {
            hd.rect(x as i32 - 2, y0 as i32 + 1, 5, 1, rgb(0x8a5a20))
        } else {
            let r = 1.3 + g.eye * 1.5;
            hd.ell(x, y0 + 1.0, r, r, rgb(0xc86c18));
            hd.ell(x, y0 + 0.8, r * 0.72, r * 0.72, rgb(0xffc840));
            hd.ell(x - 0.4, y0 + 0.4, r * 0.35, r * 0.35, rgb(0xfff4b8));
            hd.rect(x as i32, y0 as i32, 1, 2, rgb(0x120808))
        }
        // a brow like a folded wing
        hd.thick(x - k * 4.6, y0 - 0.8, x + k * 4.0, y0 - 4.2, 1.0, rgb(0x3c2e2a))
    }
    // two holes for a nose
    hd.rect(c as i32 - 1, y0 as i32 + 5, 1, 2, dark);
    hd.rect(c as i32 + 1, y0 as i32 + 5, 1, 2, dark);
    // and two rows of teeth, one behind the other
    let my = y0 as i32 + 8;
    let deep = gape.max(2);
    for y in 0..deep {
        let w = (6.0 - 2.6 * (y as f32 / deep as f32).powi(2)) as i32;
        hd.rect(c as i32 - w, my + y, w * 2 + 1, 1, if y > deep / 2 { rgb(0x4a1a1c) } else { rgb(0x200c0e) })
    }
    if gape > 6 {
        // a tongue that is the wrong colour
        hd.ell(c, (my + deep) as f32 - 2.0, 2.4, 1.6, rgb(0x5c4850))
    }
    let (ivory, old) = (rgb(0xf0e6cc), rgb(0xb8a684));
    for q in -6..7i32 {
        if q % 2 == 0 {
            let l = if q.abs() == 4 { 4 } else { 2 }.min(deep.max(3));
            hd.rect(c as i32 + q, my, 1, l, ivory);
            if gape > 3 && q.abs() < 5 {
                let y = my + deep - 1;
                hd.rect(c as i32 + q + (q < 0) as i32, y - 1 - (q.abs() == 2) as i32, 1, 2 + (q.abs() == 2) as i32, ivory)
            }
        } else if gape > 4 && q.abs() < 5 {
            hd.rect(c as i32 + q, my + 1, 1, 2, old);
            if gape > 7 && q.abs() < 4 {
                hd.rect(c as i32 + q, my + deep - 4, 1, 2, old)
            }
        }
    }
    let hd = if g.tip.abs() < 0.03 { hd } else { hd.rotated(g.tip, H) };
    im.blit(&hd, at.0 as i32 - H / 2, at.1 as i32 - H / 2 + 3)
}
