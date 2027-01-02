//! Everything that grows in a row. Each plant keeps clear of the edges of its tile so that a full bed
//! still shows the soil between the rows, and each has `LOOKS` ways of growing so no two neighbours match.
use crate::canvas::{hash, ramp, rgb, tone, Img};
use std::f32::consts::FRAC_PI_2;

mod forms;

/// How many plants of a kind differ from each other, so that a bed isn't a pattern.
pub const LOOKS: u32 = 4;
const G: i32 = 32;
const CX: f32 = 10.0;

struct Plant {
    im: Img,
    g: [u32; 5],
    v: u32,
}
impl Plant {
    /// A number from -1 to 1 that belongs to this look.
    fn j(&self, k: i32) -> f32 {
        (hash(k, 7, self.v * 31 + 5) % 201) as f32 / 100.0 - 1.0
    }
    fn pick(&self, k: i32, n: u32) -> u32 {
        hash(k, 11, self.v * 17 + 3) % n
    }
    /// A pointed leaf from (x, y) reaching (dx, dy), `w` wide, lit from the upper left.
    fn leaf(&mut self, x: f32, y: f32, dx: f32, dy: f32, w: f32, sh: usize) {
        let (px, py) = {
            let l = (dx * dx + dy * dy).sqrt().max(0.1);
            (-dy / l * w, dx / l * w)
        };
        let g = self.g;
        self.im.poly(
            &[(x, y), (x + dx * 0.55 + px, y + dy * 0.6 + py), (x + dx, y + dy), (x + dx * 0.55 - px, y + dy * 0.6 - py)],
            g[sh],
        );
        self.im.line(x as i32, y as i32, (x + dx * 0.75) as i32, (y + dy * 0.75) as i32, g[sh.saturating_sub(1)]);
    }
    /// A leaf on a stalk: a stem with a rounded blade at the end.
    fn paddle(&mut self, x: f32, y: f32, dx: f32, dy: f32, r: f32, stem: u32, sh: usize) {
        self.im.line(x as i32, y as i32, (x + dx) as i32, (y + dy) as i32, stem);
        let g = self.g;
        self.im.ell(x + dx, y + dy, r, r * 0.8, g[sh]);
        self.im.set((x + dx - r * 0.4) as i32, (y + dy - r * 0.4) as i32, g[(sh + 1).min(4)]);
        self.im.set((x + dx) as i32, (y + dy) as i32, g[sh - 1]);
    }
    /// A feathery frond.
    fn frond(&mut self, x: f32, y: f32, dx: f32, dy: f32, sh: usize) {
        let g = self.g;
        self.im.line(x as i32, y as i32, (x + dx) as i32, (y + dy) as i32, g[sh - 1]);
        for q in 2..6 {
            let k = q as f32 / 5.0;
            let (a, b) = ((x + dx * k) as i32, (y + dy * k) as i32);
            self.im.set(a - 1, b, g[sh]);
            self.im.set(a + 1, b, g[sh]);
            if q % 2 == 0 {
                self.im.set(a - 2, b - 1, g[sh]);
                self.im.set(a + 2, b - 1, g[(sh + 1).min(4)])
            }
        }
    }
    /// Leaves in a loose clump, with gaps that show the stems.
    fn clump(&mut self, at: &[(f32, f32, f32)]) {
        let g = self.g;
        for &(x, y, r) in at {
            self.im.ell(x, y + 0.8, r, r * 0.85, g[1])
        }
        for (n, &(x, y, r)) in at.iter().enumerate() {
            self.im.ell(x - 0.4, y - 0.2, r * 0.85, r * 0.7, g[2]);
            for q in 0..(r * 2.2) as i32 {
                let (a, b) = (self.j(n as i32 * 9 + q) * r * 0.75, self.j(n as i32 * 7 + q + 40) * r * 0.65);
                let c = g[if a + b < -0.4 {
                    4
                } else if a + b < r * 0.5 {
                    3
                } else {
                    1
                }];
                self.im.over((x + a) as i32, (y + b) as i32, c);
                self.im.over((x + a) as i32 + 1, (y + b) as i32, c)
            }
        }
    }
    fn berry(&mut self, x: f32, y: f32, r: f32, c: u32) {
        self.im.ball(x, y, r, r, c);
        self.im.set((x - r * 0.4) as i32, (y - r * 0.4) as i32, tone(rgb(c), 2.2))
    }
    fn blossom(&mut self, x: i32, y: i32, c: u32) {
        for (a, b) in [(0, -1), (-1, 0), (1, 0), (0, 1)] {
            self.im.set(x + a, y + b, rgb(c))
        }
        self.im.set(x, y, rgb(0xf0c848))
    }
}

/// How far along a plant is and what it will bear.
struct Row<'a> {
    id: &'a str,
    t: f32,
    ripe: bool,
    /// The colour of its leaves, then the two colours of what it bears.
    leafy: u32,
    a: u32,
    b: u32,
}

/// One planted tile, 20 by 36 with the ground at y = 32. `v` picks how this one happened to grow.
pub fn crop(form: &str, id: &str, stage: usize, n: usize, ripe: bool, dead: bool, a: u32, b: u32, v: u32) -> Img {
    let v = v % LOOKS;
    let leafy = match id {
        "winterroot" | "icemelon" | "snowpea" | "frostberry" => 0x68b0a0u32,
        "frostkale" => 0x4a9090,
        "eggplant" | "sprouts" | "hellebore" => 0x6a9a58,
        "beet" => 0x6a9a4c,
        "artichoke" => 0x84a07c,
        "carrot" | "parsnip" => 0x66ac44,
        "saltmelon" => 0x6ca888,
        "firstberry" => 0x86a860,
        "garlic" | "asparagus" => 0x78ac68,
        "lettuce" => 0x8cc458,
        "courgette" | "cucumber" => 0x549a44,
        "potato" | "yam" => 0x4c9448,
        "raspberry" | "hops" => 0x70a850,
        _ => 0x5cae48,
    };
    let t = if n == 0 { 1.0 } else { stage as f32 / n as f32 };
    let g = ramp(leafy);
    let mut p = Plant { im: Img::new(20, 36), g, v };
    let gy = G as f32;
    if dead {
        let r = ramp(0x9a7a58);
        for (k, (x, dx, h)) in [(8, -3, 6), (10, 0, 9), (12, 3, 5)].into_iter().enumerate() {
            let dx = dx + p.pick(k as i32, 3) as i32 - 1;
            let h = h - p.pick(k as i32 + 9, 3) as i32;
            p.im.line(x, G, x + dx, G - h, r[2]);
            p.im.line(x + dx, G - h, x + dx * 2, G - h + 2, r[1])
        }
        p.im.outline();
        return p.im;
    }
    if stage == 0 {
        for k in 0..4 {
            let (x, y) = (5 + k * 3 + p.pick(k, 2) as i32, 30 + p.pick(k + 5, 4) as i32);
            p.im.rect(x, y, 2, 1, rgb(0xe8d8a0));
            p.im.set(x, y + 1, rgb(0xa08858))
        }
        return p.im;
    }
    if stage == 1 && n > 2 {
        // a pair of seed leaves, leaning whichever way the light was
        let (l, h) = (p.j(1), 3.0 + p.pick(2, 3) as f32);
        p.im.line(10, G, (10.0 + l) as i32, G - h as i32, g[1]);
        p.leaf(10.0 + l, gy - h, -4.0, -2.5 + l, 1.2, 3);
        p.leaf(10.0 + l, gy - h, 4.0, -2.5 - l, 1.2, 2);
        if p.v % 2 == 1 {
            p.leaf(10.0 + l, gy - h, 0.5, -4.0, 0.9, 3)
        }
        p.im.outline();
        return p.im;
    }
    let row = Row { id, t, ripe, leafy, a, b };
    let grow = match form {
        "root" => forms::root,
        "head" => forms::head,
        "bush" => forms::bush,
        "trellis" => forms::trellis,
        "flower" => forms::flower,
        "stalks" => forms::stalks,
        "corn" => forms::corn,
        "grain" => forms::grain,
        _ => forms::gourd,
    };
    grow(&mut p, &row);
    p.im.outline();
    p.im
}
/// Three parts of `a` to one of `b`, as plain 0xRRGGBB.
fn mix_hex(a: u32, b: u32) -> u32 {
    [16, 8, 0].iter().map(|k| (((a >> k & 255) * 3 + (b >> k & 255)) / 4) << k).sum()
}
