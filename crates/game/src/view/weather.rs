//! Rain, snow, and whatever the wind carries.
use super::*;

pub(super) fn draw(w: &World, white: Sp, f: &mut Frame, (cx, cy): (i32, i32), season: usize, t: f32) {
    let wt = (t * 15.0).floor() as i32;
    match w.sky() {
        Weather::Rain | Weather::Storm => {
            let n = if w.sky() == Weather::Storm { 150 } else { 90 };
            for i in 0..n {
                let sp = 15 + (hash(i, 0, 7) % 6) as i32;
                let x = ((hash(i, 1, 7) % 2000) as i32 - wt * sp / 3 - cx).rem_euclid(f.w + 40) - 20;
                let y = ((hash(i, 2, 7) % 2000) as i32 + wt * sp - cy).rem_euclid(f.h + 40) - 20;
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
        Weather::Snow => {
            for i in 0..110 {
                let sp = 1 + (hash(i, 0, 7) % 3) as i32;
                let x = ((hash(i, 1, 7) % 2000) as i32 - wt / 2 + ((wt + i * 7) as f32 / 9.0).sin().round() as i32 * 2 - cx)
                    .rem_euclid(f.w + 8)
                    - 4;
                let y = ((hash(i, 2, 7) % 2000) as i32 + wt * sp - cy).rem_euclid(f.h + 8) - 4;
                let s = 1 + (sp == 3) as i32;
                f.world.push(quad(white, x, y).size(s, s).flat(0xe0ffffff));
            }
        }
        _ => {}
    }
    let petals = w.scene.as_ref().is_some_and(|s| s.petals) || w.fest.as_ref().is_some_and(|x| DATA.fests[x.def].id == "blossom");
    let n = if petals {
        70
    } else if w.sky() == Weather::Wind {
        40
    } else if season == 2 {
        8
    } else if season == 0 && w.sky() == Weather::Sun {
        6
    } else {
        0
    };
    let cols: [u32; 3] = if petals || season == 0 {
        [0xffc0d8, 0xffe0ec, 0xf8a0c0]
    } else if season == 2 {
        [0xe88038, 0xc84830, 0xf0b840]
    } else {
        [0x88c858, 0x68a840, 0xb0e078]
    };
    for i in 0..n {
        let sp = if w.sky() == Weather::Wind { 5 } else { 1 } + (hash(i, 0, 5) % 2) as i32;
        let x = ((hash(i, 1, 5) % 2000) as i32 + wt * sp - cx).rem_euclid(f.w + 8) - 4;
        let y = ((hash(i, 2, 5) % 2000) as i32 + wt * 2 / 3 + ((wt + i * 11) as f32 / 7.0).sin() as i32 * 3 - cy)
            .rem_euclid(f.h + 8)
            - 4;
        let flip = (wt / 3 + i) % 2;
        f.world.push(quad(white, x, y).size(2 + flip, 2 - flip).flat(rgb(cols[i as usize % 3])));
    }
}
