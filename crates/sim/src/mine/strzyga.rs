//! How Morwen o' the Hush fights. She has three tempers, and a new trick for each. Like everything else down here she
//! shows what's coming, but there is less and less time to see it.
use super::minds::Out;
use super::*;

/// What she is about, in `Mon::what`.
pub const CLAWS: u8 = 0;
/// Quills, thrown in a fan.
pub const QUILLS: u8 = 1;
/// Up into the dark, and down on your head.
pub const SWOOP: u8 = 2;
/// A scream that goes out in a ring.
pub const SCREAM: u8 = 3;
/// Eating what is in the bowls, to mend. Hit her hard enough and it's spilt.
pub const FEED: u8 = 4;
/// A temper lost: nothing stays near her.
pub const FURY: u8 = 5;

/// How far what she does when she lands can be felt.
pub const THUMP: f32 = 40.0;
/// How much of her has to be knocked off to put her off her food.
const SPILT: f32 = 0.035;

/// Seconds that she takes to get up.
pub const WAKE: f32 = 3.2;
pub fn waking(m: &Mon) -> bool {
    m.hp == m.max && m.state == ROAM && m.len == WAKE
}

/// Calm, angry, and past minding.
pub fn temper(m: &Mon) -> u8 {
    match m.hp * 3 / m.max.max(1) {
        2.. => 0,
        1 => 1,
        _ => 2,
    }
}

/// When a blow goes all the way in: while she gets her breath, while she reels, and while her hands are full.
pub fn open(m: &Mon) -> bool {
    m.reel > 0.0 || m.state == REST || m.what == FEED && matches!(m.state, WIND | STRIKE)
}

/// Decides what she does next and says how fast she goes. `d` is the way from her to you. Whatever she throws goes in
/// `out`.
pub(super) fn hunt(m: &mut Mon, d: (f32, f32), r: &mut Rng, out: &mut Out) -> (f32, f32) {
    let dist = (d.0 * d.0 + d.1 * d.1).sqrt().max(0.1);
    let u = (d.0 / dist, d.1 / dist);
    let at = (d.1 + 5.0).atan2(d.0);
    let hot = temper(m);
    let quick = [1.0, 0.85, 0.7][hot as usize];
    let done = m.t <= 0.0;
    m.fed = (m.fed - 1.0 / 60.0).max(0.0);
    if m.state != GONE && m.state != STRIKE {
        m.z = 0.0
    }
    // each new temper begins with a burst, and it has to be got away from
    if hot > m.mood && matches!(m.state, ROAM | REST) {
        m.mood = hot;
        m.what = FURY;
        m.go(WIND, 0.9);
        out.sfx = Some("gather")
    }
    match m.state {
        WIND => {
            if !done {
                // she turns with you until the last moment
                return if m.what == CLAWS { (-u.0 * 14.0, -u.1 * 14.0) } else { (0.0, 0.0) };
            }
            match m.what {
                CLAWS => {
                    let v = (dist * 3.4).clamp(120.0, 300.0);
                    (m.vx, m.vy) = (u.0 * v, u.1 * v);
                    m.go(STRIKE, 0.34);
                    out.sfx = Some("swing")
                }
                QUILLS => {
                    let n = 2 + hot as i32;
                    let shift = if m.more % 2 == 1 { 0.11 } else { 0.0 };
                    (-n..=n).for_each(|j| out.shot(m, at + shift + j as f32 * 0.2, 128.0 + hot as f32 * 14.0, 2.4));
                    out.sfx = Some("shoot");
                    m.go(STRIKE, 0.3);
                    (m.vx, m.vy) = (0.0, 0.0)
                }
                SWOOP => {
                    m.go(GONE, 1.25 * quick);
                    out.sfx = Some("whoosh")
                }
                SCREAM => {
                    m.go(STRIKE, 1.5 + hot as f32 * 0.35);
                    (m.vx, m.vy) = (0.0, 0.0);
                    out.fx.push(("hush", m.x, m.y - 4.0))
                }
                FEED => {
                    m.held = m.hp;
                    m.go(STRIKE, 3.6);
                    (m.vx, m.vy) = (0.0, 0.0)
                }
                _ => {
                    out.ring(m, 18, 0.0, 92.0, 2.2);
                    out.ring(m, 18, 0.5, 64.0, 2.6);
                    out.fx.push(("hush", m.x, m.y - 4.0));
                    out.thump = Some(THUMP + 14.0);
                    out.sfx = Some("slam");
                    m.go(REST, 1.1)
                }
            }
        }
        // overhead, where only the shadow shows; it follows you, and then it stops
        GONE => {
            m.z = 150.0;
            if done {
                m.go(STRIKE, 0.2);
                (m.vx, m.vy) = (0.0, 0.0);
                return (0.0, 0.0);
            }
            if m.part() < 0.72 {
                let v = (dist * 5.0).min(190.0 + hot as f32 * 30.0);
                return (u.0 * v, u.1 * v);
            }
        }
        STRIKE => match m.what {
            CLAWS if done => {
                if m.more > 0 {
                    m.more -= 1;
                    m.go(WIND, 0.34 * quick)
                } else {
                    m.go(REST, 1.25 * quick)
                }
            }
            CLAWS => {
                let f = 1.0 - m.part() * 0.55;
                return (m.vx * f, m.vy * f);
            }
            QUILLS if done => {
                if m.more > 0 {
                    m.more -= 1;
                    m.go(WIND, 0.4 * quick)
                } else {
                    m.go(REST, 1.0 * quick)
                }
            }
            SWOOP => {
                m.z = 150.0 * (1.0 - m.part());
                if done {
                    m.z = 0.0;
                    out.fx.push(("slam", m.x, m.y));
                    out.sfx = Some("slam");
                    out.thump = Some(THUMP);
                    if hot > 0 {
                        out.ring(m, 8 + hot as usize * 2, r.f(), 76.0, 1.5)
                    }
                    if m.more > 0 {
                        m.more -= 1;
                        m.go(WIND, 0.3)
                    } else {
                        m.go(REST, 1.45 * quick)
                    }
                }
            }
            SCREAM => {
                // rings with one way through, and it isn't where it was last time
                let beat = 0.5 * quick;
                if (m.t / beat).floor() != ((m.t + 1.0 / 60.0) / beat).floor() {
                    let (n, gap) = (20, r.below(20) as i32);
                    for j in 0..n {
                        if (j - gap).rem_euclid(n) > 3 - (hot == 2) as i32 {
                            out.shot(m, j as f32 / n as f32 * TAU, 74.0 + hot as f32 * 8.0, 2.6)
                        }
                    }
                    out.sfx = Some("shoot")
                }
                if done {
                    m.go(REST, 1.3 * quick)
                }
            }
            FEED => {
                if m.held - m.hp > (m.max as f32 * SPILT) as i32 {
                    m.reel = 2.2;
                    m.fed = 16.0;
                    m.go(REST, 0.8);
                    out.fx.push(("crit", m.x, m.y - 30.0));
                    out.sfx = Some("crit")
                } else if (m.t * 3.0).floor() != ((m.t + 1.0 / 60.0) * 3.0).floor() {
                    let n = m.max / 90;
                    m.hp = (m.hp + n).min(m.max);
                    m.held += n;
                    out.sfx = Some("gulp")
                }
                if done {
                    m.fed = 16.0;
                    m.go(REST, 0.8)
                }
            }
            _ if done => m.go(REST, 0.6),
            _ => {}
        },
        REST => {
            if done {
                m.go(ROAM, [1.1, 0.7, 0.35][hot as usize])
            }
        }
        _ if waking(m) && !done => {}
        _ => {
            if done {
                let near = dist < 60.0;
                let v: &[u8] = match (hot, near) {
                    (0, true) => &[CLAWS, CLAWS, CLAWS, SWOOP],
                    (0, false) => &[QUILLS, QUILLS, SWOOP, CLAWS],
                    (1, true) => &[CLAWS, CLAWS, SWOOP, SCREAM],
                    (1, false) => &[QUILLS, SWOOP, SCREAM, CLAWS],
                    (_, true) => &[CLAWS, CLAWS, SWOOP, SCREAM, SWOOP],
                    (_, false) => &[QUILLS, SWOOP, SWOOP, SCREAM, CLAWS],
                };
                let last = m.what;
                m.what = r.pick(v);
                if m.what == last {
                    // not the same thing over and over
                    m.what = r.pick(v)
                }
                if hot > 0 && m.fed <= 0.0 && m.hp * 10 < m.max * 6 && r.chance(0.5) {
                    m.what = FEED
                }
                m.more = match m.what {
                    CLAWS => 1 + hot,
                    QUILLS => hot,
                    SWOOP => hot,
                    _ => 0,
                };
                m.go(
                    WIND,
                    match m.what {
                        CLAWS => 0.6,
                        QUILLS => 0.65,
                        SWOOP => 0.5,
                        SCREAM => 0.85,
                        _ => 0.7,
                    } * quick,
                );
                out.sfx = Some(if m.what == SCREAM { "screech" } else { "gather" });
                return (0.0, 0.0);
            }
            // round and round you, a little nearer each time
            let side = if (m.anim * 0.35).sin() > 0.0 { 1.0 } else { -1.0 };
            let v = m.k().speed + hot as f32 * 12.0;
            let pull = if dist > 74.0 { 0.9 } else { -0.35 };
            return ((u.0 * pull - u.1 * side * 0.8) * v, (u.1 * pull + u.0 * side * 0.8) * v);
        }
    }
    (0.0, 0.0)
}
