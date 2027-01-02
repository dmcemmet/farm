//! Rain, snow, and whatever the wind carries.
use super::*;

/// Rain, snow, leaves on the wind, and the shimmer of a hot day.
pub(super) fn draw(w: &World, a: &mut Atlas, f: &mut Frame, (cx, cy): (i32, i32), season: usize, t: f32) {
    // the clock in fifteenths, and how many have gone by whole
    let ft = t * 15.0;
    let wt = ft.floor() as i32;
    let white = a.white;
    match w.sky() {
        Weather::Rain | Weather::Storm => {
            let n = if w.sky() == Weather::Storm { 150 } else { 90 };
            for i in 0..n {
                let sp = 15 + (hash(i, 0, 7) % 6) as i32;
                let x = ((hash(i, 1, 7) % 2000) as i32 - (ft * sp as f32 / 3.0) as i32 - cx).rem_euclid(f.w + 40) - 20;
                let y = ((hash(i, 2, 7) % 2000) as i32 + (ft * sp as f32) as i32 - cy).rem_euclid(f.h + 40) - 20;
                for k in 0..3 {
                    f.world.push(quad(white, x - k, y + k * 3).size(1, 3).flat(0x70c8e0ff))
                }
            }
            for i in 0..n / 3 {
                let k = wt / 3;
                let x = (hash(i, k, 9) % f.w as u32) as i32;
                let y = (hash(i, k, 10) % f.h as u32) as i32;
                let e = wt % 3;
                f.world.push(quad(white, x - e, y).size(1 + e * 2, 1).flat(0x60e0f0ff))
            }
        }
        Weather::Snow => flakes(f, white, (cx, cy), t, 260),
        Weather::Heat => shimmer(w, f, white, (cx, cy), t),
        // even a bright winter's day has a few on the air
        _ if season == 3 => flakes(f, white, (cx, cy), t, if w.sky() == Weather::Wind { 160 } else { 110 }),
        _ => {}
    }
    let petals = w.scene.as_ref().is_some_and(|s| s.petals) || w.fest.as_ref().is_some_and(|x| DATA.fests[x.def].id == "blossom");
    let windy = w.sky() == Weather::Wind;
    let wet = w.raining();
    let (kind, n) = match season {
        _ if petals => (2, 60),
        0 => (
            2,
            if windy {
                34
            } else if wet {
                0
            } else {
                14
            },
        ),
        1 => (1, if windy { 24 } else { 0 }),
        2 => (
            0,
            if windy {
                46
            } else if wet {
                10
            } else {
                26
            },
        ),
        _ => (1, 0),
    };
    for i in 0..n {
        // they sway as they come down, and turn over at each end of the swing
        let me = t + hf(i, 3, 5) * 20.0;
        let swing = (me * (1.1 + hf(i, 4, 5) * 0.7)).sin();
        let drift = if windy { 78.0 } else { 9.0 } + hf(i, 5, 5) * 12.0;
        let fall = if kind == 2 { 13.0 } else { 19.0 } + hf(i, 6, 5) * 9.0;
        let x = ((hash(i, 1, 5) % 2000) as i32 + (me * drift + swing * 11.0) as i32 - cx).rem_euclid(f.w + 14) - 7;
        let y = ((hash(i, 2, 5) % 2000) as i32 + (me * fall - swing.abs() * 5.0) as i32 - cy).rem_euclid(f.h + 14) - 7;
        let turn = if windy { (me * 7.0) as u32 } else { (swing * 1.99 + 2.0) as u32 };
        f.world.push(quad(leaf(a, kind, hash(i, 7, 5) % 5, turn % 4), x, y))
    }
}

pub(super) fn leaf(a: &mut Atlas, kind: u32, col: u32, f: u32) -> Sp {
    a.get(key("leaf", &[kind, col, f]), || art::wild::leaf(kind, col, f))
}

/// One falling star: a bright head at `(x, y)`, and a tail that runs back by `(dx, dy)` and fades. `k`: how bright, up to 1.
pub(super) fn streak(c: &mut Dc, (x, y): (i32, i32), (dx, dy): (f32, f32), k: f32) {
    let n = dx.abs().max(dy.abs()) as i32;
    let wh = c.a.white;
    for i in 0..n {
        let q = i as f32 / n as f32;
        let (a, b) = (x + (dx * q) as i32, y + (dy * q) as i32);
        let fade = (1.0 - q) * k;
        c.push(30000, quad(wh, a, b).size(if q < 0.3 { 2 } else { 1 }, 2).flat(((fade * 255.0) as u32) << 24 | 0xfffaec));
        // the night would swallow it, if it didn't bring its own light
        if i % 4 == 0 {
            c.light(a, b, 9 - (q * 4.0) as i32, 0xfff4d8, (fade * 255.0) as i32)
        }
    }
    c.light(x, y, 26, 0xfff0c0, (k * 220.0) as i32)
}

/// Falling stars, a long way off: many on the night itself, and now and then one on a clear night near it.
pub(super) fn shooting(w: &World, c: &mut Dc, (cx, cy): (i32, i32), (fw, fh): (i32, i32), t: f32) {
    let near = w.season() == 1 && (15..=21).contains(&w.dom()) && w.p.map.outdoor() && !w.raining();
    if !near || w.min < 1230.0 {
        return;
    }
    let (every, lanes) = if w.dom() == 18 { (1.9, 3) } else { (9.0, 1) };
    for lane in 0..lanes {
        let me = t / every + lane as f32 * 0.37;
        let (n, k) = (me.floor() as i32, me.fract() * every / 0.8);
        if k > 1.0 || hash(n, lane, 11) % 4 == 0 {
            continue;
        }
        let x = cx + (hash(n, lane, 12) % fw as u32) as i32 + 40;
        let y = cy + (hash(n, lane, 13) % (fh as u32 / 2)) as i32 - 10;
        let far = 70.0 + hf(n, lane, 14) * 70.0;
        let long = 46.0 * (k * 3.0).min(1.0);
        streak(c, (x - (k * far) as i32, y + (k * far * 0.6) as i32), (long, -long * 0.6), (1.0 - k * k) * 0.8)
    }
}

/// Snow in three depths: the near flakes are bigger and fall faster.
fn flakes(f: &mut Frame, white: Sp, (cx, cy): (i32, i32), t: f32, n: i32) {
    for i in 0..n {
        let near = [0, 0, 1, 1, 2, 2][hash(i, 0, 7) as usize % 6];
        let sway = (t * (0.7 + hf(i, 3, 7) * 0.6) + i as f32).sin() * (3.0 + near as f32 * 2.0);
        let fall = [16.0, 25.0, 36.0][near as usize] + hf(i, 4, 7) * 6.0;
        let x = ((hash(i, 1, 7) % 2000) as i32 + (sway - t * (5.0 + near as f32 * 3.0)) as i32 - cx).rem_euclid(f.w + 12) - 6;
        let y = ((hash(i, 2, 7) % 2000) as i32 + (t * fall) as i32 - cy).rem_euclid(f.h + 12) - 6;
        // white on snow is lost without a little shade beneath it
        let shade = 0x986c84b0;
        match near {
            0 => {
                f.world.push(quad(white, x, y + 1).size(1, 1).flat(shade));
                f.world.push(quad(white, x, y).size(1, 1).flat(0xe8ffffff))
            }
            1 => {
                f.world.push(quad(white, x, y + 2).size(2, 1).flat(shade));
                f.world.push(quad(white, x, y).size(2, 2).flat(0xf0ffffff))
            }
            _ => {
                f.world.push(quad(white, x, y + 3).size(3, 1).flat(shade));
                f.world.push(quad(white, x - 1, y + 1).size(4, 1).flat(0xf4ffffff));
                f.world.push(quad(white, x, y).size(2, 3).flat(0xf4ffffff))
            }
        }
    }
}

/// The air over hot ground: everything a little bleached, and threads of haze that climb and waver.
fn shimmer(w: &World, f: &mut Frame, white: Sp, (cx, cy): (i32, i32), t: f32) {
    let h = w.hour();
    // it builds up through the morning and lets go towards evening
    let k = ((h - 7.5) / 2.5).min((20.0 - h) / 2.5).clamp(0.0, 1.0);
    if k <= 0.0 {
        return;
    }
    let a = |v: f32| ((v * k) as u32) << 24;
    f.world.push(quad(white, 0, 0).size(f.w, f.h).flat(a(62.0) | 0xffd88c));
    for i in 0..60 {
        let life = (t * (0.16 + hf(i, 3, 23) * 0.1) + hf(i, 4, 23)).fract();
        let x = ((hash(i, 1, 23) % 2000) as i32 - cx).rem_euclid(f.w + 40) - 20;
        let y = ((hash(i, 2, 23) % 2000) as i32 - cy).rem_euclid(f.h + 60) - 10 - (life * 26.0) as i32;
        let see = (life * std::f32::consts::PI).sin() * 165.0;
        let n = 9 + (hash(i, 5, 23) % 6) as i32;
        for j in 0..n {
            let sway = (t * 2.6 + i as f32 + j as f32 * 0.75).sin() * 2.3;
            let thin = 1.0 - (j as f32 / n as f32 * 2.0 - 1.0).abs() * 0.6;
            f.world.push(quad(white, x + sway.round() as i32, y - j * 2).size(2, 2).flat(a(see * thin) | 0xfff6d8));
            f.world.push(quad(white, x + 2 + sway.round() as i32, y - j * 2).size(1, 2).flat(a(see * thin * 0.4) | 0xa05828))
        }
    }
    // the glare, coming down from the corner in slats
    for (n, (x, wd)) in [(0.18, 26), (0.33, 12), (0.52, 38), (0.8, 18)].into_iter().enumerate() {
        let on = 0.75 + 0.25 * (t * 0.4 + n as f32 * 1.7).sin();
        let x0 = (f.w as f32 * x) as i32;
        for row in 0..f.h / 6 + 1 {
            let fade = 1.0 - row as f32 * 6.0 / (f.h as f32 * 0.75);
            if fade <= 0.0 {
                break;
            }
            f.world.push(quad(white, x0 - row * 3, row * 6).size(wd, 6).flat(a(50.0 * on * fade) | 0xfff2c0))
        }
    }
}
