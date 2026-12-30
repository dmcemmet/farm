//! Rain, snow, and whatever the wind carries.
use super::*;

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
