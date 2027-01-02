//! The fight under the Mausoleum: war drums, a hurdy-gurdy that never lets go of its one note, a fiddle, and a choir that
//! sings from the chest. It goes in twelves, and the tune is the lantern theme with its teeth showing.
use super::Mixer;

/// D minor, as everything down there is.
const KEY: i32 = 50;
const SCALE: [i32; 7] = [0, 2, 3, 5, 7, 8, 10];
fn deg(d: i32) -> i32 {
    KEY + SCALE[(d - 1).rem_euclid(7) as usize] + (d - 1).div_euclid(7) * 12
}
/// A part of the piece: the roots it stands on, and twelve steps a bar for whoever has the tune. `1`..`9` are degrees of the
/// scale, `,` drops the next one an octave, `-` holds on and `.` rests.
struct Part {
    bars: usize,
    roots: &'static [i32],
    tune: &'static [&'static str],
}
const OPEN: Part = Part { bars: 4, roots: &[1], tune: &["............"] };
const FIDDLE: Part = Part {
    bars: 8,
    roots: &[1, 1, 0, 5, 1, 0, 6, 5],
    tune: &[
        "5--3-36--5-5",
        "3-23-43-21--",
        "4--2-25--4-4",
        "5-45-43-12--",
        "5--3-36--8-8",
        "7-67-54-35--",
        "6-65-43-24-3",
        "1-----,7-2,7-2",
    ],
};
const CHOIR: Part = Part {
    bars: 8,
    roots: &[1, 1, 6, 5, 1, 6, 0, 1],
    tune: &[
        "5-----3--6--",
        "5-----------",
        "8-----7--6--",
        "5--3--2-----",
        "5-----3--6--",
        "8--9--8-----",
        "7-----6--5--",
        "1-----------",
    ],
};
const ALONE: Part =
    Part { bars: 4, roots: &[1, 6, 0, 1], tune: &["5--------6-5", "3--------2-1", "2--------3-2", "1-----------"] };
const PARTS: [&Part; 5] = [&OPEN, &FIDDLE, &CHOIR, &ALONE, &CHOIR];
const BARS: usize = 32;
/// Where the last part comes crashing in, less half a bar of drums.
pub const RECKONING: usize = 23 * 12 + 6;
/// Steps a minute, over two: twelve of them make a bar.
pub const BPM: f32 = 196.0;

/// What starts at this step of a line, and for how many steps it's held.
fn at(line: &str, step: usize) -> Option<(i32, i32)> {
    let (mut slot, mut low) = (0, 0);
    let b = line.as_bytes();
    for (i, c) in b.iter().enumerate() {
        if *c == b',' {
            low = 7;
            continue;
        }
        if slot == step {
            let held = b[i + 1..].iter().take_while(|c| **c == b'-').count() as i32;
            return c.is_ascii_digit().then(|| ((c - b'0') as i32 - low, held + 1));
        }
        slot += 1;
        low = 0
    }
    None
}

impl Mixer {
    /// Writes the notes of the next eighth of the fight's music. The opening is played once, and the rest goes round.
    pub(super) fn hunt(&mut self) {
        let e = 30.0 / BPM;
        // the opening is only for the first time
        let total = self.eighth / 12;
        let bar = if total < BARS { total } else { 4 + (total - BARS) % (BARS - 4) };
        let k = self.eighth % 12;
        self.eighth += 1;
        let (mut n, mut part) = (bar, 0);
        while n >= PARTS[part].bars {
            n -= PARTS[part].bars;
            part += 1
        }
        let p = PARTS[part];
        let root = deg(p.roots[n % p.roots.len()]);
        let last = n + 1 == p.bars;
        let (full, hush) = (part == 4, part == 3);

        // the gurdy: a drone that never stops, and a worrying little figure over it
        if k == 0 {
            for (m, pan) in [(KEY - 12, -0.2), (KEY - 5, 0.2)] {
                self.note(9, m, e * 12.0, if hush { 0.03 } else { 0.04 }, pan)
            }
        }
        if !hush {
            if let Some((d, len)) = at(["1-13-21-1,7-,7", "1-13-25-43-2"][n % 2], k) {
                // it bends to whatever the bass is doing
                let m = if root == deg(0) && d == 1 { deg(2) } else { deg(d) };
                self.note(9, m, len as f32 * e * 0.9, [0.035, 0.03, 0.028, 0.0, 0.03][part], -0.45)
            }
        }

        // drums: a big one you feel, a middle one that answers, and sticks
        let roll = last && k >= 6 && part != 2 || part == 2 && last && k >= 9;
        let (big, mid) = match part {
            0 => (["X.....x.....", "X.....x..x.."][n % 2], "............"),
            1 => (["X..x..X.x...", "X..x..X..xx."][n % 2], "..o.oo..o.oo"),
            2 => ("X..x..X.xx..", "o.oo.o..o.oo"),
            3 => ("X.x.........", "............"),
            _ => (["X.xX.xX.xX.x", "X.xX.xX.xXxx"][n % 2], "oo.oo.oo.ooo"),
        };
        match big.as_bytes()[k] {
            b'X' => self.note(11, 36, 0.5, if hush { 0.26 } else { 0.38 }, 0.0),
            b'x' => self.note(11, 38, 0.35, if hush { 0.16 } else { 0.25 }, 0.1),
            _ => {}
        }
        if mid.as_bytes()[k] == b'o' && !roll {
            self.note(12, 48 + (k % 3) as i32 * 3, 0.2, 0.15, 0.35 - (k % 2) as f32 * 0.7)
        }
        if roll {
            self.note(12, 57 - k as i32, 0.25, 0.1 + 0.022 * k as f32, (k % 2) as f32 * 0.8 - 0.4)
        }
        if part == 1 || part == 2 || full {
            self.note(7, 72, 0.03, if k % 3 == 0 { 0.06 } else { 0.03 }, 0.3)
        }
        if full && k == 0 && n % 4 == 0 {
            // something very large and made of iron
            self.note(14, 62, 1.6, 0.09, 0.0);
            self.note(7, 60, 0.7, 0.14, -0.1)
        }

        // low brass, or what would be brass if anybody down here had any
        if !hush && part > 0 {
            let hit = if full { "X..x..X..x.." } else { "X.....X....." };
            if let Some(c) = hit.as_bytes().get(k).filter(|c| **c != b'.') {
                let (len, v) = if *c == b'X' { (e * 5.0, 0.1) } else { (e * 2.0, 0.07) };
                self.note(13, root - 12, len, v, 0.0);
                if full || part == 2 {
                    self.note(13, root - 5, len, v * 0.6, 0.25)
                }
            }
        } else if hush && k == 0 {
            self.note(13, root - 12, e * 11.0, 0.05, 0.0)
        }

        // whoever has the tune
        let tune = at(p.tune[n % p.tune.len()], k);
        match (part, tune) {
            (1, Some((d, len))) => {
                self.note(10, deg(d) + 12, len as f32 * e * 0.95, 0.2, 0.15);
                if n >= 4 {
                    // a second fiddle joins underneath
                    self.note(10, deg(d - 2) + 12, len as f32 * e * 0.95, 0.12, -0.3)
                }
            }
            (2 | 4, Some((d, len))) => {
                let len = len as f32 * e * 0.96;
                // women on the tune, more of them a third or a fourth below, and men an octave down
                self.note(15, deg(d) + 12, len, 0.15, 0.2);
                self.note(15, deg(d) + 12, len, 0.09, -0.35);
                self.note(15, deg(if matches!(d, 1 | 5 | 8) { d - 3 } else { d - 2 }) + 12, len, 0.105, -0.2);
                self.note(15, deg(d), len, 0.12, 0.0)
            }
            (3, Some((d, len))) => self.note(15, deg(d) + 12, len as f32 * e, 0.2, 0.05),
            _ => {}
        }
        if full {
            // the fiddle runs rings round them
            let d = p.roots[n] + [0, 2, 4, 7, 4, 2, 7, 4, 2, 4, 7, 9][k];
            let m = deg(d) + 12;
            self.note(10, if m > 84 { m - 12 } else { m }, e * 0.85, 0.08, if k % 2 == 0 { 0.5 } else { 0.35 })
        }
        // hey!
        if (part == 2 || full) && (n % 2 == 1 && (k == 6 || k == 9) || full && n % 2 == 0 && k == 9) {
            for (m, v, pan) in [(50, 0.11, 0.0), (57, 0.09, -0.4), (62, 0.07, 0.4)] {
                self.note(16, m, 0.13, v, pan)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_bar_goes_in_twelve() {
        assert_eq!(PARTS.iter().map(|p| p.bars).sum::<usize>(), BARS);
        for p in PARTS {
            assert!(p.bars % p.roots.len() == 0 && p.bars % p.tune.len() == 0);
            for b in p.tune {
                assert_eq!(b.bytes().filter(|c| *c != b',').count(), 12, "{b}")
            }
        }
    }
}
