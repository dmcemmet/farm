//! Everything you hear is worked out here: a small synthesiser, sixty-odd sound recipes and a
//! sequencer playing the score. No samples are shipped. The shell calls [`Mixer::fill`] from
//! its audio callback; nothing here allocates once a sound has been heard for the first time.
use std::collections::HashMap;
use std::f32::consts::TAU;
use std::sync::Arc;

mod hunt;

#[derive(Copy, Clone, PartialEq)]
enum W {
    Sin,
    Tri,
    Sqr,
    Saw,
    /** Noise through a one-pole low-pass at the given pitch. */
    Hiss,
}
use W::*;
/// One layer of a sound: wave, start and end pitch, delay, length, loudness.
type L = (W, f32, f32, f32, f32, f32);

fn osc(w: W, p: f32) -> f32 {
    match w {
        Sin => (p * TAU).sin(),
        Tri => 4.0 * (p - (p + 0.5).floor()).abs() - 1.0,
        Sqr => {
            if p.fract() < 0.5 {
                0.6
            } else {
                -0.6
            }
        }
        Saw => 2.0 * (p - (p + 0.5).floor()) * 0.7,
        Hiss => 0.0,
    }
}
fn bell(f: f32, at: f32, d: f32, v: f32) -> [L; 2] {
    [(Sin, f, f, at, d, v), (Sin, f * 2.76, f * 2.76, at, d * 0.4, v * 0.35)]
}
fn run(notes: &[f32], gap: f32, d: f32, v: f32) -> Vec<L> {
    notes.iter().enumerate().flat_map(|(i, f)| bell(*f, i as f32 * gap, d, v)).collect()
}

/// The recipe book.
fn recipe(name: &str) -> Vec<L> {
    match name {
        "sit" => vec![(Sin, 210.0, 130.0, 0.0, 0.06, 0.18), (Hiss, 900.0, 400.0, 0.0, 0.04, 0.08)],
        "swim" => vec![(Hiss, 500.0, 1500.0, 0.0, 0.22, 0.22)],
        "jump" => vec![(Tri, 240.0, 460.0, 0.0, 0.12, 0.2)],
        "land" => vec![(Sin, 160.0, 80.0, 0.0, 0.08, 0.3), (Hiss, 900.0, 300.0, 0.0, 0.06, 0.15)],
        "splash" => vec![(Hiss, 600.0, 3800.0, 0.0, 0.1, 0.35), (Hiss, 3000.0, 500.0, 0.08, 0.35, 0.28)],
        "door" => {
            vec![(Sin, 130.0, 90.0, 0.0, 0.12, 0.35), (Hiss, 700.0, 300.0, 0.0, 0.1, 0.2), (Tri, 420.0, 520.0, 0.06, 0.09, 0.06)]
        }
        "locked" => vec![(Sqr, 180.0, 170.0, 0.0, 0.05, 0.16), (Sqr, 180.0, 170.0, 0.09, 0.05, 0.16)],
        "deny" => vec![(Tri, 220.0, 200.0, 0.0, 0.08, 0.22), (Tri, 165.0, 150.0, 0.09, 0.12, 0.22)],
        "thud" => vec![(Sin, 120.0, 46.0, 0.0, 0.16, 0.55), (Hiss, 700.0, 200.0, 0.0, 0.08, 0.25)],
        "swing" | "whoosh" => vec![(Hiss, 700.0, 3000.0, 0.0, 0.07, 0.2), (Hiss, 3000.0, 600.0, 0.06, 0.1, 0.18)],
        "swish" => vec![(Hiss, 1800.0, 5200.0, 0.0, 0.05, 0.17), (Hiss, 5000.0, 1500.0, 0.04, 0.05, 0.13)],
        "heave" => vec![(Hiss, 260.0, 1500.0, 0.0, 0.16, 0.26), (Hiss, 1500.0, 240.0, 0.13, 0.17, 0.3)],
        "conjure" => vec![
            (Sin, 520.0, 1250.0, 0.0, 0.14, 0.13),
            (Tri, 780.0, 1870.0, 0.03, 0.14, 0.07),
            (Hiss, 900.0, 4200.0, 0.0, 0.16, 0.1),
        ],
        "ready" => vec![(Sin, 990.0, 990.0, 0.0, 0.1, 0.13), (Sin, 1485.0, 1485.0, 0.05, 0.2, 0.12)],
        "slam" => {
            vec![(Sin, 130.0, 38.0, 0.0, 0.34, 0.6), (Hiss, 1300.0, 180.0, 0.0, 0.26, 0.45), (Sqr, 90.0, 45.0, 0.0, 0.1, 0.16)]
        }
        "clank" => vec![
            (Tri, 1480.0, 1420.0, 0.0, 0.16, 0.17),
            (Sin, 3150.0, 3050.0, 0.0, 0.2, 0.09),
            (Hiss, 5000.0, 2000.0, 0.0, 0.03, 0.25),
        ],
        "crit" => vec![
            (Sqr, 300.0, 90.0, 0.0, 0.1, 0.22),
            (Hiss, 3600.0, 500.0, 0.0, 0.1, 0.42),
            (Tri, 1320.0, 1980.0, 0.02, 0.12, 0.13),
        ],
        "zap" => vec![(Saw, 1900.0, 240.0, 0.0, 0.08, 0.13), (Hiss, 6000.0, 2400.0, 0.0, 0.07, 0.17)],
        "hop" => vec![(Sin, 210.0, 430.0, 0.0, 0.09, 0.15)],
        "screech" => vec![(Tri, 2300.0, 3100.0, 0.0, 0.05, 0.07), (Tri, 2800.0, 2100.0, 0.06, 0.07, 0.06)],
        "gather" => vec![(Tri, 240.0, 520.0, 0.0, 0.32, 0.1), (Hiss, 500.0, 2100.0, 0.0, 0.32, 0.07)],
        "pour" => vec![
            (Hiss, 1600.0, 2600.0, 0.0, 0.32, 0.18),
            (Sin, 620.0, 880.0, 0.03, 0.05, 0.07),
            (Sin, 720.0, 1010.0, 0.13, 0.05, 0.07),
            (Sin, 560.0, 830.0, 0.22, 0.05, 0.06),
        ],
        "till" => vec![(Hiss, 1200.0, 350.0, 0.0, 0.16, 0.4), (Sin, 130.0, 70.0, 0.0, 0.09, 0.4)],
        "plant" => vec![(Hiss, 900.0, 500.0, 0.0, 0.05, 0.2), (Tri, 520.0, 660.0, 0.03, 0.08, 0.14)],
        "harvest" => vec![
            (Hiss, 2400.0, 900.0, 0.0, 0.06, 0.2),
            (Tri, 520.0, 520.0, 0.03, 0.09, 0.2),
            (Tri, 784.0, 784.0, 0.09, 0.14, 0.2),
        ],
        "pickup" => vec![(Tri, 660.0, 700.0, 0.0, 0.05, 0.18), (Tri, 990.0, 990.0, 0.045, 0.09, 0.18)],
        "chop" => vec![(Sin, 260.0, 110.0, 0.0, 0.08, 0.5), (Hiss, 2600.0, 700.0, 0.0, 0.07, 0.35)],
        "treefall" => {
            vec![(Hiss, 500.0, 2200.0, 0.0, 0.55, 0.22), (Sin, 95.0, 45.0, 0.5, 0.35, 0.6), (Hiss, 1800.0, 300.0, 0.5, 0.4, 0.4)]
        }
        "clink" => vec![
            (Tri, 2100.0, 2000.0, 0.0, 0.08, 0.2),
            (Sin, 3300.0, 3200.0, 0.0, 0.12, 0.1),
            (Hiss, 3000.0, 900.0, 0.0, 0.04, 0.22),
        ],
        "rockbreak" => vec![
            (Hiss, 2600.0, 350.0, 0.0, 0.25, 0.45),
            (Sin, 150.0, 60.0, 0.0, 0.14, 0.45),
            (Hiss, 1500.0, 500.0, 0.1, 0.18, 0.2),
        ],
        "break" => vec![(Hiss, 2200.0, 500.0, 0.0, 0.16, 0.4), (Tri, 320.0, 110.0, 0.0, 0.1, 0.25)],
        "cut" => vec![(Hiss, 5200.0, 2400.0, 0.0, 0.08, 0.26)],
        "lamp" => vec![(Hiss, 2400.0, 5200.0, 0.0, 0.12, 0.14), (Sin, 520.0, 700.0, 0.12, 0.1, 0.1)],
        "page" => vec![(Hiss, 1800.0, 2600.0, 0.0, 0.07, 0.16), (Sin, 170.0, 120.0, 0.1, 0.06, 0.25)],
        "rustle" => vec![(Hiss, 2800.0, 1700.0, 0.0, 0.09, 0.16), (Hiss, 1900.0, 3000.0, 0.08, 0.12, 0.14)],
        "place" => vec![(Sin, 200.0, 110.0, 0.0, 0.08, 0.4), (Hiss, 1100.0, 500.0, 0.0, 0.05, 0.2)],
        "furnace" => vec![(Hiss, 300.0, 1100.0, 0.0, 0.5, 0.4), (Sin, 70.0, 90.0, 0.0, 0.4, 0.25)],
        "chest" => {
            vec![(Tri, 180.0, 330.0, 0.0, 0.12, 0.2), (Hiss, 1400.0, 700.0, 0.0, 0.06, 0.2), (Sin, 150.0, 120.0, 0.11, 0.06, 0.3)]
        }
        "stamp" => vec![(Sin, 150.0, 70.0, 0.0, 0.08, 0.4), (Hiss, 900.0, 300.0, 0.0, 0.05, 0.25)],
        "tune" => vec![
            (Hiss, 2400.0, 900.0, 0.0, 0.22, 0.16),
            (Sin, 1400.0, 520.0, 0.03, 0.16, 0.07),
            (Hiss, 1200.0, 3000.0, 0.2, 0.1, 0.08),
        ],
        "charge" => vec![(Tri, 330.0, 660.0, 0.0, 0.16, 0.16)],
        "eat" => vec![
            (Hiss, 1700.0, 600.0, 0.0, 0.06, 0.3),
            (Hiss, 1500.0, 500.0, 0.12, 0.06, 0.3),
            (Hiss, 1300.0, 500.0, 0.24, 0.07, 0.26),
        ],
        "gulp" => vec![(Sin, 240.0, 480.0, 0.0, 0.08, 0.3), (Sin, 220.0, 440.0, 0.14, 0.09, 0.3)],
        "magic" => run(&[784.0, 988.0, 1175.0, 1568.0, 1976.0], 0.055, 0.35, 0.12),
        "levelup" => run(&[523.0, 659.0, 784.0, 1047.0, 784.0, 1047.0, 1319.0], 0.09, 0.4, 0.17),
        "fanfare" => {
            let mut v = vec![];
            for (t, d, f) in [
                (0.0, 0.14, 523.0f32),
                (0.15, 0.14, 523.0),
                (0.3, 0.14, 523.0),
                (0.45, 0.5, 698.0),
                (0.75, 0.2, 659.0),
                (0.95, 0.7, 784.0),
            ] {
                v.push((Saw, f, f, t, d + 0.1, 0.1));
                v.push((Tri, f * 0.75, f * 0.75, t, d + 0.1, 0.14))
            }
            v
        }
        "quest" => run(&[587.0, 740.0, 880.0, 1175.0], 0.1, 0.45, 0.17),
        "coin" => {
            let mut v = vec![(Sqr, 988.0, 988.0, 0.0, 0.06, 0.1)];
            v.push((Sqr, 1319.0, 1319.0, 0.06, 0.22, 0.1));
            v
        }
        "ship" => {
            vec![(Sin, 170.0, 100.0, 0.0, 0.1, 0.4), (Hiss, 900.0, 400.0, 0.0, 0.1, 0.2), (Tri, 784.0, 784.0, 0.1, 0.14, 0.14)]
        }
        "craft" => vec![
            (Tri, 1500.0, 1450.0, 0.0, 0.05, 0.2),
            (Tri, 1500.0, 1450.0, 0.12, 0.05, 0.2),
            (Tri, 880.0, 880.0, 0.24, 0.16, 0.2),
        ],
        "sizzle" => vec![(Hiss, 6000.0, 3600.0, 0.0, 0.7, 0.2), (Sin, 392.0, 392.0, 0.5, 0.18, 0.1)],
        "donate" => run(&[659.0, 880.0, 1109.0, 1319.0], 0.12, 0.6, 0.15),
        "talk" | "voice" => vec![(Tri, 300.0, 330.0, 0.0, 0.035, 0.1)],
        "heart" => run(&[880.0, 1319.0], 0.09, 0.4, 0.15),
        "emote" => vec![(Tri, 700.0, 1050.0, 0.0, 0.07, 0.16)],
        "clang" => vec![
            (Tri, 880.0, 860.0, 0.0, 0.4, 0.2),
            (Sin, 2330.0, 2300.0, 0.0, 0.5, 0.12),
            (Hiss, 4000.0, 1200.0, 0.0, 0.05, 0.3),
        ],
        "flame" => vec![
            (Hiss, 400.0, 2600.0, 0.0, 0.3, 0.35),
            (Hiss, 1800.0, 500.0, 0.25, 0.5, 0.2),
            (Sin, 523.0, 1047.0, 0.0, 0.4, 0.1),
        ],
        "bird" => vec![
            (Sin, 2500.0, 3300.0, 0.0, 0.07, 0.08),
            (Sin, 3100.0, 2500.0, 0.1, 0.06, 0.08),
            (Sin, 2700.0, 3500.0, 0.2, 0.09, 0.08),
        ],
        "bell" => {
            let mut v = bell(440.0, 0.0, 1.8, 0.24).to_vec();
            v.push((Sin, 880.0, 878.0, 0.0, 1.2, 0.12));
            v
        }
        "cast" => vec![(Hiss, 900.0, 4200.0, 0.0, 0.16, 0.2), (Tri, 1400.0, 700.0, 0.05, 0.3, 0.04)],
        "plop" => vec![(Sin, 300.0, 760.0, 0.0, 0.07, 0.32), (Hiss, 1600.0, 700.0, 0.03, 0.09, 0.14)],
        "bite" => vec![
            (Sin, 500.0, 900.0, 0.0, 0.06, 0.34),
            (Tri, 1320.0, 1320.0, 0.07, 0.09, 0.22),
            (Tri, 1320.0, 1320.0, 0.18, 0.09, 0.22),
        ],
        "hook" => vec![(Tri, 500.0, 1100.0, 0.0, 0.09, 0.25)],
        "reel" => vec![(Sqr, 1500.0, 1450.0, 0.0, 0.014, 0.08)],
        "catch" => run(&[523.0, 659.0, 784.0, 1047.0], 0.07, 0.35, 0.17),
        "ladder" => {
            vec![(Sin, 260.0, 200.0, 0.0, 0.05, 0.3), (Sin, 220.0, 170.0, 0.12, 0.05, 0.3), (Sin, 190.0, 140.0, 0.24, 0.06, 0.3)]
        }
        "descend" => vec![(Sin, 300.0, 90.0, 0.0, 0.4, 0.3), (Hiss, 900.0, 250.0, 0.0, 0.35, 0.18)],
        "hit" => vec![(Sqr, 260.0, 120.0, 0.0, 0.07, 0.2), (Hiss, 2600.0, 700.0, 0.0, 0.06, 0.34)],
        "monsterdie" => vec![(Sqr, 420.0, 70.0, 0.0, 0.26, 0.18), (Hiss, 1600.0, 300.0, 0.05, 0.25, 0.26)],
        "hurt" => vec![(Saw, 320.0, 130.0, 0.0, 0.18, 0.28), (Hiss, 1200.0, 400.0, 0.0, 0.09, 0.22)],
        "shoot" => vec![(Tri, 900.0, 300.0, 0.0, 0.14, 0.2), (Hiss, 2400.0, 900.0, 0.0, 0.1, 0.12)],
        "cluck" => vec![
            (Saw, 520.0, 700.0, 0.0, 0.05, 0.12),
            (Saw, 480.0, 640.0, 0.11, 0.05, 0.12),
            (Saw, 620.0, 900.0, 0.22, 0.11, 0.13),
        ],
        "quack" => vec![(Saw, 420.0, 330.0, 0.0, 0.1, 0.16), (Saw, 400.0, 310.0, 0.15, 0.1, 0.14)],
        "moo" => vec![(Saw, 130.0, 165.0, 0.0, 0.25, 0.2), (Saw, 165.0, 115.0, 0.22, 0.6, 0.2)],
        "baa" => (0..7).map(|k| (Saw, 330.0 - k as f32 * 6.0, 300.0 - k as f32 * 6.0, k as f32 * 0.07, 0.06, 0.14)).collect(),
        "oink" => {
            vec![(Saw, 170.0, 250.0, 0.0, 0.08, 0.2), (Hiss, 900.0, 600.0, 0.0, 0.09, 0.16), (Saw, 160.0, 230.0, 0.15, 0.08, 0.2)]
        }
        "squeak" => vec![(Sin, 1700.0, 2300.0, 0.0, 0.06, 0.12), (Sin, 1900.0, 2500.0, 0.09, 0.06, 0.12)],
        // cups together, then a happy noise from a dozen throats
        "cheers" => {
            let mut v = vec![
                (Tri, 2500.0, 2440.0, 0.0, 0.14, 0.12),
                (Tri, 2900.0, 2860.0, 0.06, 0.16, 0.1),
                (Tri, 2200.0, 2160.0, 0.11, 0.14, 0.1),
            ];
            for (k, f) in [196.0f32, 247.0, 294.0, 370.0, 440.0].into_iter().enumerate() {
                let at = 0.16 + k as f32 * 0.035;
                v.push((Saw, f, f * 1.3, at, 0.22, 0.05));
                v.push((Saw, f * 1.3, f * 1.05, at + 0.2, 0.34, 0.045))
            }
            v.push((Hiss, 1500.0, 900.0, 0.16, 0.6, 0.08));
            v
        }
        "ui_move" => vec![(Tri, 620.0, 640.0, 0.0, 0.025, 0.1)],
        "ui_ok" => vec![(Tri, 587.0, 587.0, 0.0, 0.04, 0.14), (Tri, 880.0, 880.0, 0.035, 0.08, 0.14)],
        _ => vec![],
    }
}
pub fn known(name: &str) -> bool {
    !recipe(name).is_empty()
}

/// Render a recipe to samples.
pub fn render(name: &str, rate: f32) -> Vec<f32> {
    let ls = recipe(name);
    let len = ls.iter().map(|l| l.3 + l.4).fold(0.0, f32::max) + 0.01;
    let mut out = vec![0.0; (len * rate) as usize];
    let mut seed = 0x9e37u32;
    for (w, f0, f1, at, d, v) in ls {
        let (s, n) = ((at * rate) as usize, (d * rate) as usize);
        let (mut p, mut lp) = (0.0f32, 0.0f32);
        for i in 0..n {
            let t = i as f32 / n as f32;
            let f = f0 * (f1 / f0).powf(t);
            let env = (i as f32 / (0.003 * rate)).min(1.0) * (1.0 - t) * (1.0 - t * 0.5);
            let x = if w == Hiss {
                seed ^= seed << 13;
                seed ^= seed >> 17;
                seed ^= seed << 5;
                let k = 1.0 - (-TAU * f / rate).exp();
                lp += ((seed as f32 / u32::MAX as f32) * 2.0 - 1.0 - lp) * k;
                lp * 1.6
            } else {
                p = (p + f / rate).fract();
                osc(w, p)
            };
            if let Some(o) = out.get_mut(s + i) {
                *o += x * env * v
            }
        }
    }
    out
}

// ------------------------------------------------------------------ the score

/// Lead voices.
#[derive(Copy, Clone, PartialEq)]
enum V {
    Pluck,
    Flute,
    Bell,
    Reed,
    Box_,
}
/// A piece: tempo, key (MIDI note), scale, chord roots per bar (scale degrees), the tune in
/// eighth notes per bar, and what plays it. In the tune `1`..`7` are scale degrees, `8`, `9`
/// carry on upwards, `,` before a note drops it an octave, `-` holds and `.` rests.
struct Piece {
    name: &'static str,
    bpm: f32,
    key: i32,
    scale: [i32; 7],
    chords: &'static [i32],
    tune: &'static [&'static str],
    lead: V,
    arp: u8,
    drum: u8,
    pad: f32,
}
const MAJ: [i32; 7] = [0, 2, 4, 5, 7, 9, 11];
const MIX: [i32; 7] = [0, 2, 4, 5, 7, 9, 10];
const DOR: [i32; 7] = [0, 2, 3, 5, 7, 9, 10];
const MIN: [i32; 7] = [0, 2, 3, 5, 7, 8, 10];
const PHR: [i32; 7] = [0, 1, 3, 5, 7, 8, 10];
/// The lantern theme, "5 3 6 5", turns up in most of these: whole at the title, minor below ground.
const SCORE: [Piece; 18] = [
    Piece {
        name: "title",
        bpm: 84.0,
        key: 62,
        scale: MAJ,
        chords: &[1, 6, 4, 5, 1, 6, 4, 1],
        tune: &[
            "5---3-6-", "5---3---", "4---6-8-", "7---5---", "5---3-6-", "8---9-8-", "6-5-4-2-", "1-------", "........",
            "3-4-5-3-", "6---4---", "5-6-7-5-", "8---5-6-", "5-3-6-5-", "4-3-2-7-", "1-------",
        ],
        lead: V::Box_,
        arp: 2,
        drum: 0,
        pad: 0.7,
    },
    Piece {
        name: "lantern",
        bpm: 66.0,
        key: 60,
        scale: MAJ,
        chords: &[1, 4, 6, 5],
        tune: &["5---3---", "6---5---", "3---1-2-", "2-------", "5---3---", "6---8---", "7-6-5-3-", "5-------"],
        lead: V::Bell,
        arp: 1,
        drum: 0,
        pad: 1.0,
    },
    Piece {
        name: "wedding",
        bpm: 92.0,
        key: 65,
        scale: MAJ,
        chords: &[1, 5, 6, 4, 1, 4, 5, 1],
        tune: &["3-5-8---", "7-5-2---", "3-6-8---", "6-----5-", "5---3-6-", "6-5-4-3-", "2-4-7-6-", "8-------"],
        lead: V::Flute,
        arp: 2,
        drum: 1,
        pad: 0.9,
    },
    Piece {
        name: "spring",
        bpm: 104.0,
        key: 67,
        scale: MAJ,
        chords: &[1, 5, 6, 4, 1, 5, 4, 1],
        tune: &[
            "5.3.6.5.", "3--.2.3.", "1.3.6.8.", "6---5---", "5.3.6.5.", "8--.7.5.", "6.4.5.2.", "1-------", "........",
            "2.3.5.7.", "8.6.5.3.", "4--.6---", "3.5.8.9.", "7--.5---", "6.5.4.2.", "1-------", "........", "........",
            "3---5---", "6---4---",
        ],
        lead: V::Pluck,
        arp: 2,
        drum: 1,
        pad: 0.45,
    },
    Piece {
        name: "summer",
        bpm: 112.0,
        key: 64,
        scale: MIX,
        chords: &[1, 7, 4, 1, 1, 7, 4, 5],
        tune: &[
            "1.35.3.5", "7.5.4---", "6.4.6.8.", "5---3---", "1.35.3.5", "7.9.8---", "6-5-4-3-", "2-----5-", "........",
            "9.8.7.5.", "6-6.8.6.", "5-----3-", "5.6.5.3.", "2.4.7---", "6.5.4.2.", "1-------",
        ],
        lead: V::Reed,
        arp: 3,
        drum: 2,
        pad: 0.35,
    },
    Piece {
        name: "fall",
        bpm: 88.0,
        key: 62,
        scale: DOR,
        chords: &[1, 4, 1, 7, 3, 4, 5, 1],
        tune: &[
            "5-3-6-5-",
            "6---4---",
            "5-3-1-2-",
            "2-------",
            "5-7-8-7-",
            "6-4-6-8-",
            "7-5-3-2-",
            "1-------",
            "........",
            "4-6-9-8-",
            "5---3---",
            "4-2-,7---",
            "3-5-7-5-",
            "6-----4-",
            "5-4-2-,7-",
            "1-------",
        ],
        lead: V::Flute,
        arp: 2,
        drum: 1,
        pad: 0.6,
    },
    Piece {
        name: "winter",
        bpm: 72.0,
        key: 69,
        scale: MAJ,
        chords: &[6, 4, 1, 5, 6, 4, 5, 1],
        tune: &[
            "8---7-5-", "6-------", "5---3-6-", "5-------", "8---9---", "6---8---", "7-5-4-2-", "1-------", "........",
            "........", "3-5-3---", "2-------",
        ],
        lead: V::Box_,
        arp: 1,
        drum: 0,
        pad: 0.9,
    },
    Piece {
        name: "rain",
        bpm: 70.0,
        key: 60,
        scale: DOR,
        chords: &[1, 3, 4, 1],
        tune: &["5---3---", "........", "6---5-4-", "3-------", "........", "7---5---", "4-3-1---", "........"],
        lead: V::Pluck,
        arp: 1,
        drum: 0,
        pad: 0.9,
    },
    Piece {
        name: "night",
        bpm: 60.0,
        key: 57,
        scale: MAJ,
        chords: &[1, 6, 4, 1],
        tune: &["........", "5-----3-", "6-------", "5-------", "........", "3-----8-", "6---4---", "3-------"],
        lead: V::Bell,
        arp: 1,
        drum: 0,
        pad: 1.0,
    },
    Piece {
        name: "inn",
        bpm: 126.0,
        key: 67,
        scale: MIX,
        chords: &[1, 1, 7, 7, 4, 4, 5, 1],
        tune: &[
            "1.3.5.35", "8--.5.3.", "7.5.4.24", "7---5---", "6.4.6.84", "6-8-9-8-", "7.5.4.2.", "1---1---", "5.5.3.5.",
            "8.5.3.1.", "2.4.7.4.", "5---4---", "6.6.8.6.", "4.6.9.8.", "7.6.5.2.", "1-------",
        ],
        lead: V::Reed,
        arp: 3,
        drum: 2,
        pad: 0.2,
    },
    Piece {
        name: "festival",
        bpm: 132.0,
        key: 65,
        scale: MAJ,
        chords: &[1, 4, 5, 1, 6, 4, 5, 5],
        tune: &[
            "5.3.6.5.", "6.4.8.6.", "7.5.9.7.", "8---5---", "8.8.6.8.", "6.4.6.4.", "5.7.9.7.", "5---2-3-", "3.5.8.5.",
            "4.6.8.6.", "2.5.7.9.", "8---8---", "6-8-6-3-", "4-6-4-1-", "2.4.5.7.", "5-------",
        ],
        lead: V::Flute,
        arp: 3,
        drum: 3,
        pad: 0.3,
    },
    Piece {
        name: "party",
        bpm: 152.0,
        key: 62,
        scale: MIX,
        chords: &[1, 1, 7, 7, 1, 4, 5, 1],
        tune: &[
            "1.355.35", "6.5.3.1.", "7.244.24", "5.4.2.7.", "1.355.35", "8.6.4.6.", "5.7.9.7.", "8-8.8---", "8.8.5.35",
            "6.8.6.5.", "4.7.4.24", "5.4.2.4.", "8.8.5.35", "6.8.9.8.", "7.5.4.2.", "1-1.1---",
        ],
        lead: V::Reed,
        arp: 3,
        drum: 3,
        pad: 0.3,
    },
    Piece {
        name: "mine",
        bpm: 80.0,
        key: 50,
        scale: MIN,
        chords: &[1, 1, 6, 5],
        tune: &["........", "5---3---", "6---5---", "........", "........", "8-7-5---", "3---2---", "1-------"],
        lead: V::Bell,
        arp: 1,
        drum: 1,
        pad: 0.8,
    },
    Piece {
        name: "deep",
        bpm: 66.0,
        key: 47,
        scale: PHR,
        chords: &[1, 2, 1, 7],
        tune: &["........", "5-----3-", "6-----5-", "........", "2-------", "1-------", "........", "........"],
        lead: V::Bell,
        arp: 1,
        drum: 0,
        pad: 1.1,
    },
    Piece {
        name: "boss",
        bpm: 140.0,
        key: 50,
        scale: MIN,
        chords: &[1, 1, 6, 7, 1, 1, 4, 5],
        tune: &["5.3.6.5.", "5.3.6.8.", "6.5.3.1.", "2---7---", "5.3.6.5.", "8.7.5.8.", "6-6.4.6.", "5---7---"],
        lead: V::Reed,
        arp: 3,
        drum: 3,
        pad: 0.6,
    },
    // written out in `hunt.rs`
    Piece {
        name: "hunt",
        bpm: hunt::BPM,
        key: 50,
        scale: MIN,
        chords: &[1],
        tune: &["........"],
        lead: V::Reed,
        arp: 0,
        drum: 0,
        pad: 0.0,
    },
    Piece {
        name: "reckoning",
        bpm: hunt::BPM,
        key: 50,
        scale: MIN,
        chords: &[1],
        tune: &["........"],
        lead: V::Reed,
        arp: 0,
        drum: 0,
        pad: 0.0,
    },
    Piece {
        name: "",
        bpm: 60.0,
        key: 60,
        scale: MAJ,
        chords: &[1],
        tune: &["........"],
        lead: V::Bell,
        arp: 0,
        drum: 0,
        pad: 0.0,
    },
];
/// The pieces of music, by the names that scenes and `Game` use.
pub const TRACKS: [&str; 17] = [
    "title",
    "lantern",
    "wedding",
    "spring",
    "summer",
    "fall",
    "winter",
    "rain",
    "night",
    "inn",
    "festival",
    "party",
    "mine",
    "deep",
    "boss",
    "hunt",
    "reckoning",
];

#[derive(Copy, Clone)]
struct Note {
    kind: u8,
    f: f32,
    p: f32,
    q: f32,
    t: f32,
    len: f32,
    v: f32,
    pan: f32,
    lp: f32,
    /// Two resonances, each with a past.
    res: [f32; 4],
    seed: u32,
}
struct Shot {
    s: Arc<Vec<f32>>,
    at: usize,
    step: f32,
    frac: f32,
    v: f32,
}

/// The synthesiser: it makes every sample that is heard. It knows nothing of the sound card.
pub struct Mixer {
    rate: f32,
    /// Effects already rendered.
    cache: HashMap<&'static str, Arc<Vec<f32>>>,
    shots: Vec<Shot>,
    notes: Vec<Note>,
    /// The piece being played, and the one to go to once this has faded.
    piece: usize,
    next: usize,
    /// Eighth notes since the piece began.
    eighth: usize,
    wait: f32,
    fade: f32,
    /// How loud each of them is, from 0 to 1.
    pub music: f32,
    pub sound: f32,
    echo: Vec<[f32; 2]>,
    e: usize,
    seed: u32,
    since: usize,
}
fn hz(m: i32) -> f32 {
    440.0 * 2f32.powf((m - 69) as f32 / 12.0)
}

/// A mouth, or the body of a fiddle: what goes in rings at two pitches, given in turns a sample.
fn vowel(s: &mut [f32; 4], x: f32, a: f32, b: f32) -> f32 {
    let mut ring = |i: usize, f: f32, damp: f32| {
        let g = (TAU * f).min(0.9);
        s[i] += g * s[i + 1];
        s[i + 1] += g * (x - s[i] - damp * s[i + 1]);
        s[i + 1] * damp
    };
    ring(0, a, 0.28) + ring(2, b, 0.2) * 0.8
}

impl Mixer {
    /// A silent one, for a sound card that wants this many samples a second.
    pub fn new(rate: u32) -> Mixer {
        let none = SCORE.len() - 1;
        Mixer {
            rate: rate as f32,
            cache: HashMap::new(),
            shots: Vec::with_capacity(24),
            notes: Vec::with_capacity(72),
            piece: none,
            next: none,
            eighth: 0,
            wait: 0.0,
            fade: 0.0,
            music: 0.6,
            sound: 0.8,
            echo: vec![[0.0; 2]; (rate as f32 * 0.33) as usize],
            e: 0,
            seed: 77,
            since: 0,
        }
    }
    pub fn track(&mut self, name: &str) {
        self.next = SCORE.iter().position(|p| p.name == name).unwrap_or(SCORE.len() - 1)
    }
    /// Starts an effect. One too many at once is left out.
    pub fn play(&mut self, name: &'static str) {
        if self.sound <= 0.0 || self.shots.len() >= 20 {
            return;
        }
        let r = self.rate;
        let s = self.cache.entry(name).or_insert_with(|| Arc::new(render(name, r))).clone();
        if s.is_empty() {
            return;
        }
        // small variation keeps blows and chatter from sounding like a machine
        self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let k = (self.seed >> 16 & 255) as f32 / 255.0 - 0.5;
        let vary = match name {
            "voice" => 0.35,
            "rustle" | "chop" | "clink" | "till" | "hit" | "crit" | "swish" | "swing" | "clank" | "hop" | "cluck" | "moo"
            | "baa" => 0.16,
            _ => 0.0,
        };
        self.shots.push(Shot { s, at: 0, step: 1.0 + k * vary, frac: 0.0, v: 1.0 });
    }
    /// Nothing sounding and nothing about to: the audio device can be let go to sleep.
    pub fn silent(&self) -> bool {
        self.shots.is_empty()
            && self.since > self.rate as usize
            && (self.music <= 0.0 || self.piece == SCORE.len() - 1 && self.next == self.piece)
    }

    fn note(&mut self, kind: u8, m: i32, len: f32, v: f32, pan: f32) {
        if self.notes.len() >= 64 {
            return;
        }
        self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223);
        self.notes.push(Note {
            kind,
            f: hz(m) / self.rate,
            p: 0.0,
            q: 0.0,
            t: 0.0,
            len,
            v,
            pan,
            lp: 0.0,
            res: [0.0; 4],
            seed: self.seed | 1,
        });
    }
    /// Queue whatever starts on this eighth note.
    fn beat(&mut self) {
        let p = &SCORE[self.piece];
        if matches!(p.name, "hunt" | "reckoning") {
            return self.hunt();
        }
        let e8 = 30.0 / p.bpm;
        let (bar, k) = (self.eighth / 8, self.eighth % 8);
        let deg = |d: i32| p.key + p.scale[(d - 1).rem_euclid(7) as usize] + (d - 1).div_euclid(7) * 12;
        let root = p.chords[bar % p.chords.len()];
        let (lead, arp, drum, pad) = (p.lead, p.arp, p.drum, p.pad);
        // the tune rests every third time through so it doesn't wear out its welcome
        let pass = bar / p.tune.len();
        let line = p.tune[bar % p.tune.len()].as_bytes();
        let mut i = 0;
        let mut slot = 0;
        let mut low = false;
        let mut hit = None;
        while i < line.len() {
            let c = line[i];
            i += 1;
            if c == b',' {
                low = true;
                continue;
            }
            if slot == k && c.is_ascii_digit() {
                let mut len = 1;
                while line.get(i) == Some(&b'-') {
                    len += 1;
                    i += 1
                }
                hit = Some(((c - b'0') as i32 - if low { 7 } else { 0 }, len));
                break;
            }
            low = false;
            slot += 1;
        }
        let (chord, bass) = ([deg(root) - 12, deg(root + 2) - 12, deg(root + 4) - 12], deg(root) - 24);
        let up = |d: i32| deg(d) + 12;
        if pass % 3 != 2 {
            if let Some((d, len)) = hit {
                let kind = match lead {
                    V::Pluck => 0,
                    V::Flute => 1,
                    V::Bell => 2,
                    V::Reed => 3,
                    V::Box_ => 4,
                };
                let m = up(d) - if lead == V::Reed { 12 } else { 0 };
                self.note(kind, m, len as f32 * e8, 0.17, 0.12)
            }
        }
        if k == 0 {
            for (n, m) in chord.iter().enumerate() {
                if pad > 0.0 {
                    self.note(5, *m, e8 * 8.2, 0.05 * pad, (n as f32 - 1.0) * 0.5)
                }
            }
        }
        if match drum {
            0 => k == 0,
            1 => k == 0 || k == 5,
            _ => k % 4 == 0 || k == 6,
        } && pad + arp as f32 > 0.0
        {
            self.note(6, if k == 6 { bass + 7 } else { bass }, e8 * 2.6, 0.17, 0.0)
        }
        let play = match arp {
            0 => false,
            1 => k % 4 == 2,
            2 => k % 2 == 0 && k != 0 || k == 3,
            _ => k % 2 == 1,
        };
        if play {
            let m = chord[[0, 1, 2, 1, 2, 0, 1, 2][(k + bar) % 8]] + 12;
            self.note(if arp == 3 { 0 } else { 4 }, m, e8 * 1.8, 0.06, -0.35)
        }
        if drum >= 1 && k % 4 == 2 {
            self.note(7, 60, 0.05, 0.05 * drum as f32 / 2.0, 0.25)
        }
        if drum >= 2 && k % 2 == 1 {
            self.note(7, 72, 0.025, 0.035, -0.2)
        }
        if drum >= 2 && k == 0 {
            self.note(8, 40, 0.16, 0.24, 0.0)
        }
        if drum >= 3 && k == 4 {
            self.note(8, 45, 0.12, 0.2, 0.0)
        }
        self.eighth += 1;
    }

    /// Mix into interleaved samples.
    pub fn fill(&mut self, out: &mut [f32], channels: usize) {
        let dt = 1.0 / self.rate;
        for fr in out.chunks_mut(channels.max(1)) {
            // change of track: fade, then start over
            if self.next != self.piece {
                // out of silence, straight in
                self.fade -= if SCORE[self.piece].name.is_empty() { 1.0 } else { dt * 0.9 };
                if self.fade <= 0.0 {
                    self.piece = self.next;
                    self.eighth = if SCORE[self.piece].name == "reckoning" { hunt::RECKONING } else { 0 };
                    self.wait = 0.25;
                    self.notes.clear();
                    self.fade = 0.0
                }
            } else if self.fade < 1.0 {
                let rise = if SCORE[self.piece].bpm == hunt::BPM { 5.0 } else { 0.8 };
                self.fade = (self.fade + dt * rise).min(1.0)
            }
            let (mut l, mut r) = (0.0f32, 0.0f32);
            if self.music > 0.0 {
                self.wait -= dt;
                if self.wait <= 0.0 {
                    self.wait += 30.0 / SCORE[self.piece].bpm;
                    self.beat()
                }
                self.notes.retain_mut(|n| {
                    n.t += dt;
                    n.p = (n.p + n.f).fract();
                    let t = n.t;
                    let rel = |len: f32, r: f32| if t > len { (1.0 - (t - len) / r).max(0.0) } else { 1.0 };
                    let (x, env) = match n.kind {
                        0 => (osc(Tri, n.p) * 0.8 + osc(Sin, n.p * 2.0) * 0.25, (t * 300.0).min(1.0) * (-t * 4.2).exp()),
                        1 => {
                            let vib = 1.0 + (t * 32.0).sin() * 0.0035 * (t * 3.0).min(1.0);
                            n.p = (n.p + n.f * (vib - 1.0)).fract();
                            (osc(Sin, n.p) + osc(Sin, n.p * 2.0) * 0.16, (t * 18.0).min(1.0) * rel(n.len, 0.14) * 0.85)
                        }
                        2 => {
                            n.q = (n.q + n.f * 3.5).fract();
                            (osc(Sin, n.p + osc(Sin, n.q) * 0.18 * (-t * 5.0).exp()), (t * 400.0).min(1.0) * (-t * 1.7).exp())
                        }
                        3 => {
                            let x = osc(Sqr, n.p) * 0.55 + osc(Tri, n.p) * 0.4;
                            n.lp += (x - n.lp) * 0.22;
                            (n.lp, (t * 40.0).min(1.0) * rel(n.len * 0.85, 0.09) * 0.8)
                        }
                        4 => {
                            n.q = (n.q + n.f * 4.0).fract();
                            (osc(Sin, n.p) + osc(Sin, n.q) * 0.3 * (-t * 14.0).exp(), (t * 500.0).min(1.0) * (-t * 3.0).exp())
                        }
                        5 => {
                            n.q = (n.q + n.f * 1.004).fract();
                            let x = osc(Saw, n.p) + osc(Saw, n.q);
                            n.lp += (x - n.lp) * 0.055;
                            (n.lp, (t * 1.6).min(1.0) * rel(n.len - 0.5, 0.9))
                        }
                        6 => (osc(Tri, n.p) + osc(Sin, n.p) * 0.5, (t * 120.0).min(1.0) * (-t * 2.2).exp()),
                        7 => {
                            n.seed ^= n.seed << 13;
                            n.seed ^= n.seed >> 17;
                            n.seed ^= n.seed << 5;
                            let x = n.seed as f32 / u32::MAX as f32 * 2.0 - 1.0;
                            n.lp += (x - n.lp) * 0.5;
                            (x - n.lp, (-t / n.len * 2.0).exp())
                        }
                        // a wheel on gut strings: two of them not quite agreeing, through a small wooden box
                        9 => {
                            n.q = (n.q + n.f * 1.006).fract();
                            let x = osc(Saw, n.p) + osc(Saw, n.q);
                            n.lp += (x - n.lp) * 0.16;
                            let y = vowel(&mut n.res, n.lp, 620.0 * dt, 1500.0 * dt);
                            (n.lp * 0.5 + y * 0.7, (t * 30.0).min(1.0) * rel(n.len, 0.06))
                        }
                        // a fiddle, dug into
                        10 => {
                            let vib = (t * 36.0).sin() * 0.006 * ((t - 0.12) * 5.0).clamp(0.0, 1.0);
                            n.p = (n.p + n.f * vib).fract();
                            let x = osc(Saw, n.p) * (1.0 + 0.5 * (-t * 22.0).exp());
                            n.lp += (x - n.lp) * 0.42;
                            let y = vowel(&mut n.res, n.lp, 1100.0 * dt, 2600.0 * dt);
                            (n.lp * 0.55 + y * 0.6, (t * 55.0).min(1.0) * rel(n.len, 0.07))
                        }
                        // the big drum: a skin as wide as a table
                        11 => {
                            n.seed ^= n.seed << 13;
                            n.seed ^= n.seed >> 17;
                            n.seed ^= n.seed << 5;
                            let x = n.seed as f32 / u32::MAX as f32 * 2.0 - 1.0;
                            n.lp += (x - n.lp) * 0.09;
                            let body = ((n.f / dt * 0.85 * t - 1.9 * (-t * 22.0).exp()) * TAU).sin();
                            (body + n.lp * 2.2 * (-t * 30.0).exp(), (t * 700.0).min(1.0) * (-t / n.len * 3.4).exp())
                        }
                        // a smaller one, hit with a stick
                        12 => {
                            n.seed ^= n.seed << 13;
                            n.seed ^= n.seed >> 17;
                            n.seed ^= n.seed << 5;
                            let x = n.seed as f32 / u32::MAX as f32 * 2.0 - 1.0;
                            n.lp += (x - n.lp) * 0.35;
                            let body = ((n.f / dt * t - 1.1 * (-t * 40.0).exp()) * TAU).sin();
                            (body * 0.9 + n.lp * (-t * 60.0).exp(), (-t / n.len * 3.6).exp())
                        }
                        // brass, opening as it swells
                        13 => {
                            n.q = (n.q + n.f * 1.003).fract();
                            let x = osc(Saw, n.p) + osc(Saw, n.q);
                            n.lp += (x - n.lp) * (0.05 + 0.16 * (t * 7.0).min(1.0) * (-t * 1.6).exp());
                            (n.lp, (t * 26.0).min(1.0) * rel(n.len, 0.12))
                        }
                        // iron
                        14 => {
                            n.q = (n.q + n.f * 1.414).fract();
                            let x = osc(Sin, n.p + osc(Sin, n.q) * 0.7 * (-t * 1.2).exp());
                            (x, (-t * 2.4).exp())
                        }
                        // voices from the chest: a bright open vowel, arrived at from just underneath
                        15 => {
                            let scoop = -0.035 * (-t * 16.0).exp();
                            let vib = (t * 33.0).sin() * 0.007 * ((t - 0.25) * 3.0).clamp(0.0, 1.0);
                            n.p = (n.p + n.f * (scoop + vib)).fract();
                            n.q = (n.q + n.f * (1.005 + scoop + vib * 0.6)).fract();
                            let x = osc(Saw, n.p) + osc(Saw, n.q);
                            n.lp += (x - n.lp) * 0.3;
                            let y = vowel(&mut n.res, n.lp, 820.0 * dt, 1350.0 * dt);
                            (y * 0.95 + n.lp * 0.16, (t * 16.0).min(1.0) * rel(n.len, 0.16))
                        }
                        // and a shout
                        16 => {
                            n.p = (n.p + n.f * 0.25 * (-t * 9.0).exp()).fract();
                            let x = osc(Saw, n.p) * 2.0;
                            n.lp += (x - n.lp) * 0.4;
                            let y = vowel(&mut n.res, n.lp, 560.0 * dt, (1900.0 - 1500.0 * t) * dt);
                            (y * 1.2, (t * 60.0).min(1.0) * rel(n.len, 0.09))
                        }
                        _ => (((60.0 * t - 26.0 * (-t * 30.0).exp()) * TAU).sin(), (-t * 16.0).exp()),
                    };
                    let s = x * env * n.v;
                    l += s * (1.0 - n.pan.max(0.0));
                    r += s * (1.0 + n.pan.min(0.0));
                    t < 0.3 || env > 0.002
                });
                let k = self.music * self.fade;
                // a little room
                let w = self.echo[self.e];
                self.echo[self.e] = [l * 0.3 + w[1] * 0.34, r * 0.3 + w[0] * 0.34];
                self.e = (self.e + 1) % self.echo.len();
                l = (l + w[0]) * k;
                r = (r + w[1]) * k;
            }
            let mut m = 0.0;
            self.shots.retain_mut(|s| {
                let (a, b) = (s.s[s.at], s.s.get(s.at + 1).copied().unwrap_or(0.0));
                m += (a + (b - a) * s.frac) * s.v;
                s.frac += s.step;
                while s.frac >= 1.0 {
                    s.frac -= 1.0;
                    s.at += 1
                }
                s.at < s.s.len()
            });
            m *= self.sound;
            if m == 0.0 && self.music <= 0.0 {
                self.since = self.since.saturating_add(1)
            } else {
                self.since = 0
            }
            let soft = |x: f32| x / (1.0 + x.abs() * 0.35);
            let (l, r) = (soft((l + m) * 1.25), soft((r + m) * 1.25));
            for (i, o) in fr.iter_mut().enumerate() {
                *o = match i {
                    0 => {
                        if channels == 1 {
                            (l + r) * 0.5
                        } else {
                            l
                        }
                    }
                    1 => r,
                    _ => 0.0,
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_sound_is_written() {
        for s in sim::event::SFX.iter().chain(["voice"].iter()) {
            let v = render(s, 22050.0);
            assert!(v.iter().any(|x| x.abs() > 0.01), "{s} is silent");
            assert!(v.iter().all(|x| x.is_finite() && x.abs() < 1.5), "{s} is too loud");
        }
    }
    #[test]
    fn every_track_plays_without_clipping() {
        for t in TRACKS {
            let mut m = Mixer::new(16000);
            m.music = 1.0;
            m.track(t);
            let mut b = vec![0.0; 16000 * 24];
            m.fill(&mut b, 2);
            let e = b.iter().map(|x| x * x).sum::<f32>() / b.len() as f32;
            assert!(e > 1e-5, "{t} is silent");
            assert!(b.iter().all(|x| x.is_finite() && x.abs() <= 1.0), "{t} clips");
        }
    }
    #[test]
    fn tunes_have_eight_slots_a_bar() {
        for p in &SCORE {
            for b in p.tune {
                assert_eq!(b.bytes().filter(|c| *c != b',').count(), 8, "{} {b}", p.name)
            }
        }
    }
}
