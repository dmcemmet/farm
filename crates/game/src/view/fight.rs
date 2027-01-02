//! The look of a fight: weapons in hand, the marks they leave in the air, and monsters giving themselves away.
use super::*;
use sim::arms::*;
use sim::mine::*;

/// Something drawn for a moment where a blow told.
#[derive(Clone, Copy, Debug)]
pub enum Mark {
    /// Four or eight points of light.
    Star(bool),
    /// A ring going outwards along the ground.
    Ring,
    /// Cracks in the floor.
    Crack,
    /// Thorns coming up all round.
    Briar,
    /// A ball of fire.
    Blast,
}
/// How long each lasts.
fn lasts(m: Mark) -> f32 {
    match m {
        Mark::Star(big) => 0.12 + big as i32 as f32 * 0.08,
        Mark::Ring | Mark::Blast => 0.35,
        Mark::Crack => 1.4,
        Mark::Briar => 0.8,
    }
}

/// The colour of what a weapon leaves in the air.
pub fn glow(k: Knack) -> u32 {
    match k {
        Knack::Burn => 0xf09040,
        Knack::Chill => 0x9cd8d8,
        Knack::Thorn => 0x98c060,
        Knack::Spore => 0xc8b070,
        Knack::Spark => 0xf0e488,
        Knack::Light => 0xffdc88,
        Knack::Seek => 0xb8dce0,
        Knack::Hush => 0xc8b888,
        Knack::Sap => 0xb8c878,
        Knack::Keen => 0xd0dcd8,
        _ => 0xe8e4d8,
    }
}
fn pale(c: u32) -> u32 {
    let f = |s: u32| (((c >> s) & 255) + 255) / 2;
    f(16) << 16 | f(8) << 8 | f(0)
}

/// Fill the pixels that `f` gives a colour to, in rows.
fn raster(c: &mut Dc, z: i32, x0: i32, y0: i32, w: i32, h: i32, f: impl Fn(f32, f32) -> u32) {
    let wh = c.a.white;
    for y in y0..y0 + h {
        let (mut from, mut was) = (x0, 0);
        for x in x0..=x0 + w {
            let k = if x == x0 + w { 0 } else { f(x as f32 + 0.5, y as f32 + 0.5) };
            if k != was {
                if was >> 24 != 0 {
                    c.push(z, quad(wh, from, y).size(x - from, 1).flat(was))
                }
                (from, was) = (x, k)
            }
        }
    }
}

/// A crescent from angle `a` to angle `b` about a point, thin and faint where it began. Circles are seen from above at a
/// slant, so they are a little flatter than they are wide.
#[allow(clippy::too_many_arguments)]
pub(super) fn slash(c: &mut Dc, z: i32, x: f32, y: f32, r: f32, thick: f32, a: f32, b: f32, col: u32, fade: f32) {
    let n = r as i32 + 2;
    let span = b - a;
    let tail = ((fade * 150.0) as u32) << 24 | col;
    let body = ((fade * 235.0) as u32) << 24 | col;
    let edge = ((fade * 250.0) as u32) << 24 | pale(pale(col));
    if span.abs() < 0.05 || fade <= 0.02 {
        return;
    }
    raster(c, z, x as i32 - n, y as i32 - n, n * 2, n * 2, |px, py| {
        let (dx, dy) = (px - x, (py - y) / 0.82);
        let q = (dx * dx + dy * dy).sqrt();
        if q > r || q < r - thick {
            return 0;
        }
        // how far along the sweep this is
        let mut t = (dy.atan2(dx) - a) * span.signum();
        t = t.rem_euclid(TAU);
        let u = t / span.abs();
        if u > 1.0 {
            return 0;
        }
        let inner = r - thick * u.powf(0.7) * (1.0 - ((u - 0.9).max(0.0) * 6.0));
        if q < inner {
            0
        } else if u < 0.35 {
            tail
        } else if q > r - 1.6 {
            edge
        } else {
            body
        }
    })
}

/// A streak from the hand outwards, with a point on it.
fn streak(c: &mut Dc, z: i32, from: (f32, f32), aim: (f32, f32), near: f32, far: f32, half: f32, col: u32, fade: f32) {
    let body = ((fade * 200.0) as u32) << 24 | col;
    let core = ((fade * 250.0) as u32) << 24 | pale(pale(col));
    let n = far as i32 + 3;
    raster(c, z, from.0 as i32 - n, from.1 as i32 - n, n * 2, n * 2, |px, py| {
        let (dx, dy) = (px - from.0, py - from.1);
        let along = dx * aim.0 + dy * aim.1;
        let off = (dx * aim.1 - dy * aim.0).abs();
        if along < near || along > far {
            return 0;
        }
        let u = (along - near) / (far - near);
        let w = half * if u > 0.75 { (1.0 - u) * 4.0 } else { u / 0.75 };
        if off > w + 0.3 {
            0
        } else if off < w * 0.4 {
            core
        } else {
            body
        }
    })
}

/// How a blow looks at one moment: where the weapon points, how far it is held out, and what it has swept through.
struct Move {
    at: f32,
    out: f32,
    trail: Option<(f32, f32, f32)>,
}
pub(super) fn smooth(k: f32) -> f32 {
    let k = k.clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}
/// Where a weapon is at this point of a blow, and what it has swept through.
fn blow(b: &Blade, a: &Action, step: u8, big: bool) -> Move {
    let k = a.t / a.dur;
    let m = b.style.moves();
    let aim = a.aim.1.atan2(a.aim.0);
    // left to right, then right to left; to the player's eye a first blow always comes down
    let s = if step % 2 == 0 { 1.0 } else { -1.0 } * if a.aim.0 < -0.3 { -1.0 } else { 1.0 };
    let l = m.lands;
    // it hangs back, goes through quickly, and settles
    let go = smooth((k - l * 0.45) / (l * 0.8));
    let fade = 1.0 - smooth((k - l * 1.35) / 0.3);
    let live = k > l * 0.5 && fade > 0.0;
    match b.style {
        Style::Staff => {
            let lift = smooth(k / l) * (1.0 - smooth((k - l) * 2.0));
            Move { at: aim - s * 0.9 * (1.0 - lift), out: lift * 4.0, trail: None }
        }
        Style::Knife | Style::Spear => {
            let back = smooth(k / (l * 0.6)) * (1.0 - go);
            let home = smooth((k - l * 1.6) / 0.4);
            let far = if b.style == Style::Knife { 7.0 } else { 12.0 } * if big { 1.4 } else { 1.0 };
            let tilt = if big { 0.0 } else { s * 0.16 };
            Move { at: aim + tilt, out: far * go * (1.0 - home) - 5.0 * back, trail: live.then_some((aim + tilt, go, fade)) }
        }
        _ if big && b.style == Style::Sword => {
            let turn = smooth((k - 0.12) / 0.62);
            let from = aim - s * 1.6;
            let fade = 1.0 - smooth((k - 0.72) / 0.25);
            Move { at: from + s * turn * TAU, out: 3.0, trail: (turn > 0.02).then_some((from, turn * TAU * s, fade)) }
        }
        _ => {
            let wide = m.wide.min(1.5) + if step as usize + 1 == m.row.len() { 0.25 } else { 0.0 };
            let from = aim - s * (wide + 0.35 * smooth(k / (l * 0.5)));
            let sweep = s * (wide * 2.0 + 0.2) * go;
            Move {
                at: from + sweep + s * 0.12 * smooth((k - l * 1.4) * 2.0),
                out: 2.0 + go,
                trail: live.then_some((from, sweep, fade)),
            }
        }
    }
}

const TURNS: f32 = 24.0;
/// A weapon turned to point along an angle, with the hand in the middle of the picture.
fn arm_sprite(c: &mut Dc, id: ItemId, tier: u8, at: f32) -> Sp {
    let n = (at / TAU * TURNS).round().rem_euclid(TURNS) as u32;
    c.get("arm", &[id.0 as u32, tier as u32, n], || {
        let k = match arm(id.key()).map(|b| b.style) {
            Some(Style::Heavy) => 1.5,
            Some(Style::Knife) => 1.15,
            _ => 1.35,
        };
        art::loot::held(id.key(), tier).turned(n as f32 / TURNS * TAU + PI / 4.0, 72, k)
    })
}

/// The player with a weapon at work. Gives back how they stand, and draws the rest.
pub(super) fn wield(c: &mut Dc, w: &World, l: &Look, t: f32) -> Option<Pose> {
    let p = &w.p;
    let top = p.y - art::life::shoulder(l, false) as f32 - p.z + 2.0;
    let (id, b, m, big, land) = match &p.act {
        Some(a) => {
            let ActKind::Strike(id, step, big) = a.kind else { return None };
            let b = arm(id.key())?;
            (id, b, blow(b, a, step, big), big, a.t / a.dur / b.style.moves().lands)
        }
        // holding one back: drawn behind, and trembling once it is ready
        None if p.power > 0.15 => {
            let h = p.held()?;
            let b = arm(h.id.key())?;
            let full = p.power >= b.style.moves().charge;
            let (vx, vy) = p.dir.v();
            let aim = (vy as f32).atan2(vx as f32);
            let s = if vx < 0 { -1.0 } else { 1.0 };
            let shake = if full { ((t * 40.0).sin() > 0.0) as i32 as f32 * 0.12 } else { 0.0 };
            let at = match b.style {
                Style::Knife | Style::Spear => aim,
                Style::Staff => -PI / 2.0 + 0.2 * s,
                _ => aim - s * 2.1,
            };
            (h.id, b, Move { at: at + shake, out: if b.style == Style::Staff { 3.0 } else { -4.0 }, trail: None }, false, 0.0)
        }
        _ => return None,
    };
    let (s, k) = m.at.sin_cos();
    let hand = (k * (6.0 + m.out), s * (4.5 + m.out * 0.8) + 3.0);
    let (hx, hy) = ((p.x + hand.0).round(), (top + hand.1).round());
    // behind you when it points away
    let z = p.y as i32 + if s < -0.35 { -1 } else { 1 };
    let sp = arm_sprite(c, id, p.tier(id.key()), m.at);
    let q = quad(sp, hx as i32 - 36, hy as i32 - 36);
    c.push(z, q);
    let col = glow(b.knack);
    let ready = b.style.moves().charge;
    if p.act.is_none() && p.power >= ready {
        let on = (t * 9.0).sin() * 0.5 + 0.5;
        c.push(z, q.flat(((30.0 + on * 90.0) as u32) << 24 | pale(col)));
        c.light(hx as i32, hy as i32, 30, col, 150)
    } else if p.act.is_none() {
        // light gathers along it
        let u = p.power / ready;
        for i in 0..4 {
            let a = i as f32 * 1.7 + t * 5.0;
            let r = 16.0 * (1.0 - u) + 3.0;
            let wh = c.a.white;
            let (x, y) = (hx + k * 9.0 + a.cos() * r, hy + s * 9.0 + a.sin() * r);
            c.push(z + 1, quad(wh, x as i32, y as i32).size(1, 1).flat(rgb(pale(col))))
        }
    }
    if let Some((a, sweep, fade)) = m.trail {
        let from = (p.x, top + 4.0);
        let front = p.y as i32 + 2;
        match b.style {
            Style::Knife | Style::Spear => {
                let aim = (a.cos(), a.sin());
                let far = b.reach * if big { 1.25 } else { 1.0 } * (0.5 + 0.5 * sweep);
                let near = if big && b.style == Style::Knife { -34.0 } else { 11.0 };
                streak(c, front, from, aim, near, far, if big { 4.5 } else { 2.6 }, col, fade)
            }
            _ => {
                let r = b.reach + if big { 9.0 } else { 0.0 };
                let thick = if b.style == Style::Heavy { 19.0 } else { 15.0 };
                slash(c, front, from.0, from.1, r, thick, a, a + sweep, col, fade)
            }
        }
        // steel catches the light; magic gives its own
        let shine = if b.knack.magic() { 170.0 } else { 80.0 };
        let on = a + if matches!(b.style, Style::Knife | Style::Spear) { 0.0 } else { sweep * 0.7 };
        c.light((p.x + on.cos() * 24.0) as i32, (top + on.sin() * 20.0) as i32, 42, col, (fade * shine) as i32)
    }
    if b.style == Style::Staff && p.act.is_some() {
        let on = (1.0 - (land - 0.8).abs()).max(0.0);
        c.light((hx + k * 12.0) as i32, (hy + s * 12.0) as i32, 44, col, (on * 200.0) as i32)
    }
    // hands as near to the grip as sleeves allow; the sprite is mirrored when you face left
    let side = if p.dir == Dir::Left { -1.0 } else { 1.0 };
    let half = |v: f32, m: f32| ((v / 2.0).round() * 2.0).clamp(-m, m) as i8;
    let (rx, ry) = (half(hand.0 * side, 10.0), half(hand.1, 10.0));
    let both = matches!(b.style, Style::Heavy | Style::Spear | Style::Staff);
    let (lx, ly) = if both { (half(hand.0 * side - k * side * 4.0, 10.0), half(hand.1 - s * 4.0, 10.0)) } else { (-6, 6) };
    Some(if p.dir == Dir::Up || p.dir == Dir::Down {
        // the arm that has it is the one on that side
        if rx < -2 && !both {
            Pose::Reach(false, rx, ry, 6, 6)
        } else {
            Pose::Reach(false, lx.min(rx), ly, rx.max(lx), ry)
        }
    } else {
        Pose::Reach(false, rx, ry, lx, ly)
    })
}

impl View {
    fn mark(&mut self, m: Mark, x: f32, y: f32, r: f32, col: u32) {
        self.marks.push((m, x, y, 0.0, r, col))
    }
    /// Bits of whatever was hit.
    pub fn crumbs(&mut self, x: f32, y: f32, col: u32, n: u8) {
        for i in 0..n {
            let (a, b, d) = (self.rnd() * TAU, self.rnd(), self.rnd());
            self.bits.push(Bit {
                x,
                y: y + 6.0,
                z: 8.0,
                vx: a.cos() * (24.0 + b * 50.0),
                vy: a.sin() * (14.0 + b * 26.0),
                vz: 50.0 + d * 70.0,
                t: 0.0,
                life: 0.45 + d * 0.35,
                col: tone(rgb(col), (i % 3) as f32 - 1.0) & 0xffffff,
                size: 2 + (i % 4 == 0) as i32,
                kind: 0,
            })
        }
    }
    /// What a fight's events look like. False if it isn't one of them.
    pub(super) fn fight_fx(&mut self, kind: &str, x: f32, y: f32) -> bool {
        match kind {
            "hit" => self.mark(Mark::Star(false), x, y, 7.0, 0xfff4d8),
            "spark" => {
                self.mark(Mark::Star(false), x, y, 6.0, 0xffe0a0);
                self.crumbs(x, y, 0xf0d8a0, 3)
            }
            "crit" => self.mark(Mark::Star(true), x, y, 13.0, 0xffd880),
            "ready" => self.mark(Mark::Star(true), x, y - 8.0, 8.0, 0xfff0c0),
            "slam" | "hush" => {
                let far = if kind == "hush" { 84.0 } else { 50.0 };
                self.mark(Mark::Crack, x, y, 24.0, 0x2a2224);
                self.mark(Mark::Ring, x, y, far, 0xe8dcc0);
                self.crumbs(x, y, 0x9a9088, 14)
            }
            "flare" => {
                self.mark(Mark::Ring, x, y, 82.0, 0xffdc88);
                self.mark(Mark::Star(true), x, y - 14.0, 18.0, 0xffe8a8)
            }
            "briar" => self.mark(Mark::Briar, x, y, 90.0, 0x7a9c50),
            "blast" => {
                self.mark(Mark::Blast, x, y, 44.0, 0xf08838);
                self.mark(Mark::Crack, x, y + 6.0, 20.0, 0x2a2224);
                self.crumbs(x, y, 0xf0a050, 12)
            }
            "puff" => self.mark(Mark::Blast, x, y, 17.0, 0xf08838),
            _ => return false,
        }
        true
    }
    /// Ages the marks that blows leave, and drops those that are done.
    pub(super) fn tick_marks(&mut self, dt: f32) {
        self.busy |= !self.marks.is_empty() || !self.arcs.is_empty();
        for m in &mut self.marks {
            m.3 += dt
        }
        self.marks.retain(|m| m.3 < lasts(m.0));
        for a in &mut self.arcs {
            a.2 += dt
        }
        self.arcs.retain(|a| a.2 < 0.16);
    }
    /// Draws them.
    pub(super) fn marks(&self, c: &mut Dc) {
        for &(m, x, y, t, r, col) in &self.marks {
            let k = t / lasts(m);
            let (xi, yi) = (x as i32, y as i32);
            if !c.seen(xi - 90, yi - 90, 180, 180) {
                continue;
            }
            let wh = c.a.white;
            match m {
                Mark::Star(big) => {
                    let n = (r * (0.5 + k * 0.6)) as i32;
                    let w = if k < 0.5 { 2 } else { 1 };
                    let z = yi + 40;
                    c.push(z, quad(wh, xi - n, yi).size(n * 2 + 1, w).flat(rgb(pale(col))));
                    c.push(z, quad(wh, xi, yi - n).size(w, n * 2 + 1).flat(rgb(pale(col))));
                    let d = if big { n * 2 / 3 } else { n / 3 };
                    for i in 1..=d {
                        for (sx, sy) in [(1, 1), (1, -1), (-1, 1), (-1, -1)] {
                            c.push(z, quad(wh, xi + i * sx, yi + i * sy).size(1, 1).flat(rgb(col)))
                        }
                    }
                    c.push(z, quad(wh, xi - 1, yi - 1).size(3, 3).flat(0xffffffff))
                }
                Mark::Ring | Mark::Blast => {
                    let q = r * (1.0 - (1.0 - k) * (1.0 - k));
                    let fire = matches!(m, Mark::Blast);
                    let n = q as i32 + 2;
                    let a = (((1.0 - k) * 220.0) as u32) << 24;
                    let (z, th) = if fire { (yi + 30, q * (1.0 - k * 0.8)) } else { (-27000, 5.0 * (1.0 - k) + 1.0) };
                    raster(c, z, xi - n, yi - n, n * 2, n * 2, |px, py| {
                        let (dx, dy) = (px - x, (py - y) / if fire { 0.95 } else { 0.62 });
                        let e = (dx * dx + dy * dy).sqrt() + if fire { ((dx * 0.7).sin() + (dy * 0.9).cos()) * 1.6 } else { 0.0 };
                        if e > q || e < q - th {
                            0
                        } else if fire && e < q * 0.55 {
                            a | 0xffe8a8
                        } else if e > q - 1.5 && !fire {
                            a | pale(col)
                        } else {
                            a | col
                        }
                    });
                    c.light(xi, yi, (r * 1.4) as i32, if fire { 0xff9040 } else { col }, ((1.0 - k) * 210.0) as i32)
                }
                Mark::Crack => {
                    let a = (((1.0 - k) * 1.6).min(1.0) * 190.0) as u32;
                    for i in 0..9 {
                        let mut at = (x, y);
                        let mut d = i as f32 / 9.0 * TAU + (xi * 7 + i * 13) as f32 % 0.5;
                        for j in 0..(r / 3.0) as i32 {
                            d += ((i * 31 + j * 17 + xi) % 7 - 3) as f32 * 0.12;
                            at = (at.0 + d.cos() * 3.0, at.1 + d.sin() * 1.9);
                            let w = if j < 3 { 3 } else { 2 };
                            c.push(-27500, quad(wh, at.0 as i32, at.1 as i32).size(w, 1).flat(a << 24 | col))
                        }
                    }
                }
                Mark::Briar => {
                    let up = (k * 5.0).min(1.0) * if k > 0.7 { (1.0 - k) / 0.3 } else { 1.0 };
                    for i in 0..26 {
                        let a = i as f32 * 2.4;
                        let q = 20.0 + (i * 37 % 60) as f32;
                        let (bx, by) = (x + a.cos() * q, y + a.sin() * q * 0.66);
                        let h = ((7 + i * 5 % 8) as f32 * up) as i32;
                        for j in 0..h {
                            let bend = (j * j / 14) * if i % 2 == 0 { 1 } else { -1 };
                            let tip = j > h - 4;
                            let k = if tip { rgb(0xb8c878) } else { rgb(if j % 3 == 0 { 0x5c7440 } else { col }) };
                            c.push(by as i32, quad(wh, bx as i32 + bend, by as i32 - j).size(if tip { 1 } else { 2 }, 1).flat(k))
                        }
                    }
                }
            }
        }
        for &((x0, y0), (x1, y1), t) in &self.arcs {
            let wh = c.a.white;
            let n = 9;
            let (dx, dy) = (x1 - x0, y1 - y0);
            let l = (dx * dx + dy * dy).sqrt().max(1.0);
            let mut from = (x0, y0);
            for i in 1..=n {
                let k = i as f32 / n as f32;
                let j = if i == n { 0.0 } else { ((i * 7919 + (t * 40.0) as i32 * 104729) % 11 - 5) as f32 };
                let to = (x0 + dx * k - dy / l * j, y0 + dy * k + dx / l * j);
                let m = (to.0 - from.0).abs().max((to.1 - from.1).abs()).max(1.0) as i32;
                for q in 0..=m {
                    let u = q as f32 / m as f32;
                    let (x, y) = (from.0 + (to.0 - from.0) * u, from.1 + (to.1 - from.1) * u);
                    c.push(18000, quad(wh, x as i32, y as i32).size(2, 2).flat(if q % 3 == 0 { 0xffffffff } else { 0xfff0e488 }))
                }
                from = to
            }
            c.light(((x0 + x1) / 2.0) as i32, ((y0 + y1) / 2.0) as i32, l as i32, 0xf0e488, 170)
        }
    }

    /// Everything that lives in the mine.
    pub(super) fn monsters(&mut self, m: &Mine, c: &mut Dc, t: f32) {
        for q in &m.mons {
            let (mut x, y) = (q.x as i32, q.y as i32);
            if !c.seen(x - 60, y - 270, 120, 280) {
                continue;
            }
            self.busy = true;
            let k = q.k();
            if k.id == "unsaid" {
                self.strzyga(c, q, t);
                continue;
            }
            if k.id == "eel" {
                self.eel(c, q, t);
                continue;
            }
            let wet = k.ai == Ai::Lurk && m.map.at(q.x as i32 / 16, q.y as i32 / 16) == sim::map::G::Water;
            let boss = k.ai == Ai::Boss;
            let reeling = q.reel > 0.0;
            use art::beasts::{beast, FRAMES};
            let cycle = |fps: f32| (q.anim * fps) as u32 % FRAMES;
            let once = |u: f32| ((u * FRAMES as f32) as u32).min(FRAMES - 1);
            let (mood, f) = match q.state {
                _ if q.dead || reeling => ("hurt", (t * 10.0) as u32 % FRAMES),
                HID => ("hid", 0),
                ROAM | WIND if wet => ("wet", cycle(8.0)),
                WIND => ("wind", once(q.part())),
                // a hop goes up once; everything else keeps moving for as long as it takes
                STRIKE if k.ai == Ai::Hop && q.what == 9 => ("move", cycle(14.0)),
                STRIKE if k.ai == Ai::Hop => ("strike", once(q.part())),
                STRIKE => ("strike", cycle(16.0)),
                REST => ("rest", cycle(8.0)),
                _ => ("move", cycle(if boss { 6.0 } else { 10.0 })),
            };
            let wind = if q.state == WIND && !reeling { q.part() } else { 0.0 };
            let nth = art::beasts::MOODS.iter().position(|m| *m == mood).unwrap_or(9) as u32;
            let sp = c.get("mon", &[q.kind as u32, nth, f], || {
                if mood == "hid" {
                    art::critters::monster(k.id, 9)
                } else {
                    beast(k.id, mood, f)
                }
            });
            let (w, h) = (sp.w as i32, sp.h as i32);
            let fly = if matches!(k.ai, Ai::Fly | Ai::Shade) { 8 } else { 0 };
            if q.state == GONE {
                // only a little cold smoke says where it was, and then where it will be
                let r = 3.0 + q.part() * 8.0;
                for i in 0..6 {
                    let a = i as f32 + q.anim * 2.0;
                    let wh = c.a.white;
                    let s = if q.part() < 0.6 { 2 } else { 1 };
                    let at = (x + (a.cos() * r) as i32, y - 14 + (a.sin() * r * 0.6) as i32);
                    c.push(y, quad(wh, at.0, at.1).size(s, s).flat(0xc0786a70))
                }
                continue;
            }
            if mood != "hid" {
                c.pool(x, y + 2, if boss { 48 } else { 17 })
            }
            // it shakes before it strikes, and squashes when it's hit
            let (mut sx, mut sy) = (0, 0);
            if wind > 0.45 {
                x += ((t * 30.0) as i32 % 2) * 2 - 1
            }
            if q.flash > 0.08 {
                (sx, sy) = (3, -3)
            }
            if q.dead {
                let u = 1.0 - (q.flash / 0.18).clamp(0.0, 1.0);
                (sx, sy) = ((u * 9.0) as i32, -(u * h as f32 * 0.6) as i32)
            }
            let (ww, hh) = (w + sx, h + sy);
            let base = quad(sp, x - ww / 2, y - hh + 3 - q.z as i32 - fly).size(ww, hh).flip(q.vx < -1.0 && !boss);
            let my = y - q.z as i32 - fly;
            if q.dead {
                let a = (q.flash * 1300.0).clamp(0.0, 220.0) as u32;
                c.push(y, base.flat(a << 24 | pale(k.col.0)));
                continue;
            }
            c.push(y, base);
            if k.ai == Ai::Shade && q.state == WIND && wind < 0.5 {
                // coming out of nothing
                c.push(y, base.flat((((0.5 - wind) * 2.0 * 230.0) as u32) << 24 | 0xd8c8b0))
            }
            if q.slow > 0.0 {
                c.push(y, base.flat(if q.cold { 0x609cd8e0 } else { 0x3878a048 }))
            }
            if wind > 0.0 {
                let on = ((q.anim * (10.0 + wind * 14.0)).sin() * 0.5 + 0.5) * wind;
                c.push(y, base.flat(((on * 150.0) as u32) << 24 | 0xffd8a0))
            }
            if q.flash > 0.1 {
                c.push(y, base.flat(0xc0fff8e8))
            }
            let wh = c.a.white;
            if wind > 0.0 {
                let head = my - if boss { 104 } else { 46 } - (wind < 0.2) as i32 * 2;
                if matches!(k.ai, Ai::Shoot) || boss && q.what < 2 {
                    // what it is about to throw
                    let r = 2.0 + wind * if boss { 9.0 } else { 5.0 };
                    let oy = if boss { my - 36 } else { my - 16 };
                    raster(c, y + 1, x - 13, oy - 13, 26, 26, |px, py| {
                        let e = ((px - x as f32).powi(2) + (py - oy as f32).powi(2)).sqrt();
                        if e < r * 0.55 {
                            0xffffffff
                        } else if e < r {
                            0xe0000000 | k.col.1
                        } else {
                            0
                        }
                    });
                    c.light(x, oy, 24 + (wind * 26.0) as i32, k.col.1, (wind * 200.0) as i32)
                } else {
                    // a mark over its head
                    for (dx, dy, w, h, col) in [(-2, -1, 5, 10, 0xff2a1c1c), (-1, 0, 3, 5, 0xffffd070), (-1, 6, 3, 2, 0xffffd070)]
                    {
                        c.push(16000, quad(wh, x + dx, head + dy).size(w, h).flat(col))
                    }
                }
            }
            if reeling {
                for i in 0..3 {
                    let a = t * 7.0 + i as f32 * TAU / 3.0;
                    let (sx, sy) = (x + (a.cos() * 11.0) as i32, my - if boss { 88 } else { 40 } + (a.sin() * 3.0) as i32);
                    c.push(y + if a.sin() > 0.0 { 2 } else { -1 }, quad(wh, sx - 1, sy).size(3, 1).flat(0xffffe08c));
                    c.push(y + if a.sin() > 0.0 { 2 } else { -1 }, quad(wh, sx, sy - 1).size(1, 3).flat(0xffffe08c))
                }
            }
            if q.burn.0 > 0.0 {
                let cols: [u32; 3] = if q.burn.2 { [0xc8b070, 0xc8845c, 0xe8d8a8] } else { [0xf07830, 0xffc050, 0xfff0b0] };
                for i in 0..6 {
                    let u = (t * 1.7 + i as f32 * 0.37).fract();
                    let (dx, s) = ((i * 5 % 17) - 8, if u < 0.5 { 2 } else { 1 });
                    c.push(
                        y + 1,
                        quad(wh, x + dx, my - 6 - (u * 24.0) as i32 - i % 3 * 5).size(s, s).flat(rgb(cols[i as usize % 3])),
                    )
                }
                if !q.burn.2 {
                    c.light(x, my - 10, 30, 0xff9040, 130)
                }
            }
            if q.guarded() && (t * 1.3 + q.anim).fract() < 0.12 {
                c.push(y + 1, quad(wh, x - 7, my - 17).size(4, 1).flat(0xffffffff));
                c.push(y + 1, quad(wh, x - 8, my - 16).size(2, 1).flat(0xffffe8c8))
            }
            if q.hp < q.max && !boss {
                c.push(y + 60, quad(wh, x - 9, y + 3).size(18, 3).flat(0xff201028));
                c.push(y + 60, quad(wh, x - 8, y + 4).size((16 * q.hp / q.max).max(1), 1).flat(0xffd86048))
            }
            if matches!(k.id, "ember" | "magslime" | "cinderbat") {
                c.light(x, my - 16, 46, 0xff8040, 160)
            }
            if matches!(k.id, "crab" | "bonelamp" | "jelly") {
                c.light(x, my - 20, 46, k.col.1, 150)
            }
        }
        for s in &m.shots {
            self.busy = true;
            let (x, y) = (s.x as i32, s.y as i32);
            if m.kind == sim::mine::FloorKind::Under {
                super::strzyga::quill(c, s.x, s.y, (s.vx, s.vy), s.life * 3.0, t);
                continue;
            }
            let f = (t * 8.0) as u32 % 2;
            if s.vx == 0.0 && s.vy == 0.0 {
                // a lick of flame left on the floor
                let sp = c.get("lick", &[f], || {
                    let mut im = Img::new(10, 12);
                    let o = f as f32;
                    im.poly(
                        &[(1.0, 11.0), (2.5, 5.0 - o), (4.0, 7.0), (5.5 - o * 0.5, 1.0 + o), (7.0, 6.0), (9.0, 11.0)],
                        rgb(0xe86c28),
                    );
                    im.poly(&[(3.0, 11.0), (4.5, 6.0 + o), (7.0, 11.0)], rgb(0xffd870));
                    im
                });
                c.push(y + 10, quad(sp, x - 5, y - 2));
                c.light(x, y + 4, 24, 0xff8040, 150);
                continue;
            }
            let sp = c.get("shot", &[s.col, f], || {
                let mut im = Img::new(10, 10);
                let r = if f == 0 { 4.0 } else { 3.4 };
                im.ell(4.5, 4.5, r, r, rgb(s.col));
                im.ell(4.0, 4.0, 2.0, 2.0, rgb(0xffffff));
                im.outline();
                im
            });
            c.push(y + 10, quad(sp, x - 5, y - 5));
            tail(c, y + 9, (s.x, s.y), (s.vx, s.vy), s.col, 3);
            c.light(x, y, 28, s.col, 170);
        }
        for b in &m.bolts {
            self.busy = true;
            let col = glow(b.blow.knack);
            let z = b.y as i32 + 12;
            if b.through {
                // a wave, bent across the way it goes
                let a = b.vy.atan2(b.vx);
                let r = 15.0;
                let (x, y) = (b.x - a.cos() * 9.0, b.y - a.sin() * 9.0);
                let fade = (b.life * 5.0).min(1.0);
                slash(c, z, x, y, r, 7.0, a, a + 1.1, col, fade);
                slash(c, z, x, y, r, 7.0, a, a - 1.1, col, fade)
            } else {
                let r = if b.big { 9.0 } else { 3.6 } + ((t * 14.0).sin() * 0.5);
                let n = r as i32 + 3;
                raster(c, z, b.x as i32 - n, b.y as i32 - n, n * 2, n * 2, |px, py| {
                    let e = ((px - b.x).powi(2) + (py - b.y).powi(2)).sqrt();
                    if e < r * 0.5 {
                        0xffffffff
                    } else if e < r * 0.85 {
                        rgb(pale(col))
                    } else if e < r + 0.6 {
                        rgb(col)
                    } else {
                        0
                    }
                });
                tail(c, z - 1, (b.x, b.y), (b.vx, b.vy), col, if b.big { 7 } else { 5 })
            }
            c.light(b.x as i32, b.y as i32, if b.big { 58 } else { 36 }, col, 190)
        }
    }
}

/// Dots left behind by something in the air.
fn tail(c: &mut Dc, z: i32, at: (f32, f32), v: (f32, f32), col: u32, n: i32) {
    let wh = c.a.white;
    for i in 1..=n {
        let k = i as f32 * 0.022;
        let s = (4 - i * 4 / (n + 1)).max(1);
        let a = (200 - i * 150 / n) as u32;
        c.push(z, quad(wh, (at.0 - v.0 * k) as i32 - s / 2, (at.1 - v.1 * k) as i32 - s / 2).size(s, s).flat(a << 24 | col))
    }
}
