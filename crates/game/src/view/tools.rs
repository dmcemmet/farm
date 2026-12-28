//! Work with tools: how they are swung, and what the swing leaves behind.
use super::fight::{slash, smooth};
use super::*;
use sim::player::charge_area;

const STEPS: f32 = 48.0;
/// When in a swing the blow tells.
const LANDS: f32 = 0.45;

fn mix(a: f32, b: f32, k: f32) -> f32 {
    a + (b - a) * k
}

/// How near somebody working sideways is drawn: just ahead of whatever stands in the same row of tiles.
pub(super) fn beside(y: f32) -> i32 {
    (y as i32).div_euclid(16) * 16 + 17
}

/// How far something just struck is knocked aside, in pixels.
pub(super) fn jolt(w: &World, at: (i32, i32)) -> i32 {
    let Some(a) = w.p.act.as_ref().filter(|a| a.done && a.target == at && a.bit != Bite::Miss) else { return 0 };
    let away = if w.p.dir == Dir::Left { -1 } else { 1 };
    let k = a.t / a.dur - LANDS;
    away * if a.hold > 0.0 {
        1 + (a.charge > 0) as i32
    } else if k < 0.12 {
        -1
    } else {
        (k < 0.22) as i32
    }
}

/// A tool at one angle. `long` and `flat` as in `art::tools::swung`.
#[allow(clippy::too_many_arguments)]
fn put(c: &mut Dc, z: i32, id: ItemId, tier: u8, x: f32, y: f32, a: f32, long: f32, side: f32, flat: f32) {
    let n = (a / TAU * STEPS).round().rem_euclid(STEPS) as u32;
    let (l, f) = ((long * 8.0).round() as u32, (flat * 4.0).round() as u32);
    let sp = c.get("swung", &[id.0 as u32, tier as u32, n, l, f, (side > 0.0) as u32], || {
        art::tools::swung(id.key(), tier, n as f32 / STEPS * TAU, l as f32 / 8.0, side, f as f32 / 4.0)
    });
    let h = art::tools::SPAN / 2;
    c.push(z, quad(sp, x.round() as i32 - h, y.round() as i32 - h))
}

/// Water on its way from the rose to the ground.
fn pour(c: &mut Dc, from: (f32, f32), z: i32, to: &[(i32, i32)], t: f32, k: f32) {
    let wh = c.a.white;
    for (i, &(tx, ty)) in to.iter().enumerate() {
        let far = i as f32 * 0.03;
        for j in 0..14u32 {
            let u = (t * 3.4 + j as f32 / 14.0).fract();
            // the first drops have to get there, and the last ones too
            if u > (k - 0.3 - far) * 6.0 || k > 0.82 && u < (k - 0.82) * 6.0 {
                continue;
            }
            let h = hash(j as i32, i as i32, 5);
            let (ex, ey) = ((tx * 16 + 3) as f32 + (h % 11) as f32, (ty * 16 + 5) as f32 + (h / 16 % 9) as f32);
            let (x, y) = (mix(from.0, ex, u), mix(from.1, ey, u) - (u * PI).sin() * 7.0);
            let col = [0xffd8f0f8, 0xff90c8e0, 0xffb8e0f0][j as usize % 3];
            c.push(z.max(ey as i32), quad(wh, x as i32, y as i32).size(1 + (j % 4 == 0) as i32, 3).flat(col))
        }
    }
}

/// The player with a tool at work: how they stand, and how far they lean into it. Draws the tool.
pub(super) fn work(c: &mut Dc, w: &World, l: &Look, t: f32) -> Option<(Pose, i32, i32)> {
    let p = &w.p;
    let (id, k, charge, a) = match &p.act {
        Some(a) => match a.kind {
            ActKind::Swing(id) => (id, (a.t / a.dur).clamp(0.0, 0.999), a.charge, Some(a)),
            _ => return None,
        },
        None if p.charge > 0.0 => (p.held()?.id, LANDS * 0.62, p.charge as u8, None),
        _ => return None,
    };
    let key = id.key();
    let tier = p.tier(key);
    let bit = a.map_or(Bite::Miss, |a| a.bit);
    let top = p.y - art::life::shoulder(l, false) as f32 - p.z + 2.0;
    let sx = if p.dir == Dir::Left { -1.0 } else { 1.0 };
    let flank = matches!(p.dir, Dir::Left | Dir::Right);
    let front = if flank { beside(p.y) + 1 } else { p.y as i32 + if p.dir == Dir::Up { -1 } else { 1 } };
    // up and back, down fast, and a moment to come home
    let wind = smooth(k / (LANDS * 0.62));
    let go = ((k - LANDS * 0.62) / (LANDS * 0.38)).clamp(0.0, 1.0).powi(2);
    let home = smooth((k - 0.76) / 0.24);
    let ready = if a.is_none() && p.charge >= 1.0 { ((t * 34.0).sin() > 0.0) as i32 as f32 } else { 0.0 };
    let steel = art::items::TIER_COL[tier.min(5) as usize];
    let half = |v: f32, m: f32| ((v / 2.0).round() * 2.0).clamp(-m, m) as i8;
    let (vx, vy) = p.dir.v();
    // drawn back, then right down into it, and slowly up again
    let bent = |deep: f32| -> (i8, f32, f32) {
        let up = if a.is_some() { home } else { 0.0 };
        let n = (mix(-wind, deep, go) * (1.0 - up)).round() as i8;
        let ((x, y), _) = art::chars::bend(p.dir, n);
        (n, x as f32 * sx, y as f32)
    };

    if key == "can" {
        // held out, tipped, and set level again
        let tip = if a.is_some() { smooth((k - 0.08) / 0.25) * (1.0 - home) } else { 0.0 };
        let n = (tip * 4.0).round() as u32;
        let sp = c.get("canned", &[id.0 as u32, tier as u32, n], || {
            art::items::tool("can", tier).turned(n as f32 / 4.0 * 0.62, 32, 1.2)
        });
        let up = ready - if a.is_none() { 2.0 } else { 0.0 };
        let (dx, dy) = match p.dir {
            Dir::Up => (7.0, -3.0),
            Dir::Down => (0.0, 5.0),
            _ => (sx * 11.0, 1.0),
        };
        let stoop = (tip * 1.4).round() as i8;
        let (bx, by) = art::chars::bend(p.dir, stoop).0;
        let (x, y) = (p.x + dx + bx as f32 * sx, top + dy + by as f32 + up - tip * 2.0);
        c.push(front, quad(sp, x as i32 - 16, y as i32 - 14).flip(p.dir == Dir::Left));
        if a.is_some() {
            let rose = if flank { (x + sx * 9.0, y + 3.0) } else { (x + 8.0, y + 3.0) };
            let area = charge_area(charge.min(tier), a.map_or((0, 0), |a| a.target), p.dir);
            pour(c, rose, front, &area, t, k)
        }
        let r = if flank { (half(8.0, 10.0), half(dy - 4.0, 10.0)) } else { (4, half(dy - 4.0, 10.0)) };
        return Some((Pose::Work(stoop, if flank { r.0 } else { -4 }, r.1, r.0, r.1), 0, 0));
    }

    if key == "scythe" {
        // low and level, right across the front
        let aim = (vy as f32).atan2(vx as f32);
        let go = smooth((k - LANDS * 0.4) / (LANDS * 1.1));
        let from = aim - sx * (1.3 + 0.7 * wind);
        let at = from + sx * 3.7 * go;
        let (s, q) = at.sin_cos();
        let (hx, hy) = (q * 8.0, s * 5.0 + 5.0);
        let stoop = (go * 6.0 * (1.0 - home)).min(1.0).round() as i8;
        let (bx, by) = art::chars::bend(p.dir, stoop).0;
        let (bx, by) = (bx as f32 * sx, by as f32);
        let z = if flank { beside(p.y) } else { p.y as i32 } + if s < -0.3 { -1 } else { 1 };
        put(c, z, id, tier, p.x + hx + bx, top + hy + by, at, 0.75 + 0.25 * q.abs(), sx, 0.8);
        let fade = 1.0 - smooth((k - LANDS * 1.5) / 0.25);
        if go > 0.04 {
            slash(c, front + 1, p.x, top + 7.0, 30.0, 9.0, from, from + sx * 3.7 * go, 0xdce8dc, fade * 0.55)
        }
        let r = (half(hx * sx, 10.0), half(hy, 10.0));
        let b = (half(hx * sx - 3.0, 10.0), half(hy + 1.0, 10.0));
        return Some(if flank {
            (Pose::Work(stoop, r.0, r.1, b.0, b.1), 0, 0)
        } else {
            (Pose::Work(stoop, b.0.min(r.0), b.1, r.0.max(b.0), r.1), 0, 0)
        });
    }

    // axe, pickaxe and hoe go over the shoulder: 0 is straight up, a quarter turn is level in front
    let full = a.is_some() && charge > 0 && key != "hoe";
    let back = -0.75 - 0.35 * full as i32 as f32 - 0.12 * ready - 0.1 * if a.is_none() { p.charge } else { 0.0 };
    let end = match key {
        "axe" => 1.45,
        "pick" => 1.8,
        _ => 2.05,
    };
    let after = ((k - LANDS) / 0.3).clamp(0.0, 1.0);
    let spring = match bit {
        Bite::Off => -1.1 * (after * PI).sin(),
        Bite::In => -0.16 * (after * PI).sin(),
        Bite::Miss => 0.12 * (after * PI).sin(),
    };
    let phi = mix(mix(mix(0.4, back, wind), end, go) + if k > LANDS { spring } else { 0.0 }, 0.8, home);
    let (s, q) = phi.sin_cos();
    let (hand, at, long, flat) = if flank {
        ((sx * (s * 5.0 + 1.0), 3.0 - q * 8.0), -PI / 2.0 + sx * phi, 1.0, 1.0)
    } else {
        // swung towards you, or away: seen from above, most of the length goes into the ground
        let v = if p.dir == Dir::Down { s * 0.75 - q } else { -q.abs() * 0.95 - s.max(0.0) * 0.55 };
        let y = if p.dir == Dir::Down { 4.0 - q * 9.0 + s * 3.0 } else { 3.0 - q * 8.0 };
        // round the side of your head when your back is turned
        let (x, tilt) = if p.dir == Dir::Up { (7.0, 0.5) } else { (2.0, 0.16) };
        ((x, y), if v < 0.0 { -PI / 2.0 + tilt } else { PI / 2.0 - tilt }, v.abs().max(0.3), 0.55)
    };
    let deep = if key == "axe" && !full { 2.0 } else { 3.0 };
    let (stoop, bx, by) = bent(if bit == Bite::Off { mix(deep, 1.0, after) } else { deep });
    // half a step back, to have room for it
    let lean = (vx as f32 * -4.0 * wind * (1.0 - home)).round();
    let (hx, hy) = (hand.0 + bx + lean, hand.1 + by);
    // on top of what it lands on, when that is nearer than you
    let over = front + if p.dir == Dir::Down && go > 0.3 { 20 } else { 0 };
    put(c, over, id, tier, p.x + hx, top + hy, at, long, if flank { sx } else { 1.0 }, flat);
    // what it cuts through the air
    let fade = 1.0 - smooth((k - LANDS) / 0.22);
    if flank && go > 0.05 && fade > 0.0 {
        let from = -PI / 2.0 + sx * back;
        let (thick, col) = if full { (15.0, 0xffe6b0) } else { (9.0, steel) };
        slash(
            c,
            front + 1,
            p.x + lean + sx * 2.0 + bx * 0.5,
            top + 4.0 + by * 0.5,
            27.0,
            thick,
            from,
            from + sx * (end - back) * go,
            col,
            fade * 0.75,
        )
    } else if full && go > 0.05 && fade > 0.0 {
        let wh = c.a.white;
        let far = if p.dir == Dir::Down { 24.0 } else { -14.0 } * go;
        for (i, dx) in [(0, -1), (1, 1), (2, 4)] {
            let y0 = top - 12.0 + i as f32 * 3.0;
            let (a, b) = (y0.min(top + far), y0.max(top + far));
            c.push(
                front + 1,
                quad(wh, p.x as i32 + dx, a as i32).size(1, (b - a) as i32).flat((fade * 150.0) as u32 * 0x100_0000 | 0xffe6b0),
            )
        }
    }
    // hands: one at the grip, one further up the shaft
    let (ax, ay) = (at.cos() * long * 5.0, at.sin() * long * 5.0);
    let r = (half(hand.0 * sx, 10.0), half(hand.1, 10.0));
    let b = (half((hand.0 + ax) * sx, 10.0), half(hand.1 + ay, 10.0));
    Some((
        if flank { Pose::Work(stoop, b.0, b.1, r.0, r.1) } else { Pose::Work(stoop, -2, half(hand.1 + 1.0, 10.0), 4, r.1) },
        lean as i32,
        0,
    ))
}
