//! Chests of every sort: a barrelled lid seen from a little above, and the box under it.
use crate::canvas::*;

/// A chest of any size and make.
pub struct Coffer<'a> {
    pub w: i32,
    /// Rows of lid and rows of box.
    pub lid: i32,
    pub body: i32,
    pub wood: u32,
    pub metal: u32,
    /// Where the bands go, from the left, each two wide.
    pub bands: &'a [i32],
    pub lock: Option<u32>,
}

impl Coffer<'_> {
    /// How the light falls on the lid, from its back edge at 0 to its lip at 1.
    fn lit(t: f32) -> f32 {
        if t < 0.3 {
            0.2 + t * 4.6
        } else {
            1.6 - (t - 0.3) * 4.1
        }
    }
    /// Draws it with its top left corner here.
    pub fn draw(&self, im: &mut Img, x: i32, y: i32) {
        let (wood, metal) = (rgb(self.wood), rgb(self.metal));
        let seam = y + self.lid;
        let band = |i: i32| self.bands.iter().find(|b| (**b..**b + 2).contains(&i)).map(|b| i - b);
        // the lid: rounded over at the back, its lip turned down in front
        for j in 0..self.lid {
            let l = Self::lit(j as f32 / (self.lid - 1) as f32);
            let inset = [2, 1][..].get(j as usize).copied().unwrap_or(0);
            for i in inset..self.w - inset {
                let edge = if i == inset {
                    0.5
                } else if i >= self.w - inset - 2 {
                    -0.8
                } else {
                    0.0
                };
                let c = if let Some(k) = band(i) {
                    tone(metal, l + 0.4 - k as f32 * 1.1)
                } else {
                    // boards run the length of it, with a little grain
                    let groove = j % 3 == 2 && j + 1 < self.lid;
                    let grain = hash(i / 3, y + j, 7) % 5 == 0;
                    tone(wood, l + edge - groove as i32 as f32 * 0.9 - grain as i32 as f32 * 0.35)
                };
                im.set(x + i, y + j, c)
            }
        }
        // the box, set back under the lip and in its shadow
        for j in 0..self.body {
            for i in 1..self.w - 1 {
                let l = match j {
                    0 => -2.6,
                    1 => -1.5,
                    _ if j == self.body - 1 => -1.9,
                    _ => -0.3 - j as f32 / self.body as f32 * 0.6,
                };
                let edge = if i == 1 {
                    0.5
                } else if i >= self.w - 3 {
                    -0.8
                } else {
                    0.0
                };
                let c = if let Some(k) = band(i) {
                    tone(metal, l + 0.2 - k as f32 * 1.1)
                } else {
                    let groove = j > 1 && j == self.body / 2 + 1;
                    let grain = hash(i / 3, y + j, 11) % 5 == 0;
                    tone(wood, l + edge - groove as i32 as f32 * 1.0 - grain as i32 as f32 * 0.35)
                };
                im.set(x + i, seam + j, c)
            }
        }
        // a stud in every band, above and below the seam
        for b in self.bands {
            for y in [seam - 2, seam + 3] {
                im.set(x + b, y, tone(metal, 2.2))
            }
        }
        if let Some(c) = self.lock {
            let (r, m) = (ramp(c), x + self.w / 2);
            im.rect(m - 2, seam - 2, 4, 6, r[2]);
            im.rect(m - 2, seam - 2, 4, 1, r[4]);
            im.rect(m - 2, seam - 1, 1, 4, r[3]);
            im.rect(m + 1, seam - 1, 1, 5, r[1]);
            im.rect(m - 2, seam + 3, 4, 1, r[1]);
            im.rect(m - 1, seam, 2, 2, rgb(0x3a2620));
            im.rect(m - 1, seam + 4, 4, 1, tone(rgb(self.wood), -2.2))
        }
    }
}
