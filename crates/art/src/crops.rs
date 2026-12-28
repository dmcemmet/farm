//! Everything that grows in a row. Each plant keeps clear of the edges of its tile so that a full bed
//! still shows the soil between the rows, and each has `LOOKS` ways of growing so no two neighbours match.
use crate::canvas::{hash, ramp, rgb, tone, Img};
use std::f32::consts::FRAC_PI_2;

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
    match form {
        "root" => {
            let h = 5.0 + t * 7.0;
            let fan: &[(f32, f32, usize)] = &[(-5.0, 0.55, 1), (5.0, 0.6, 1), (-3.2, 0.9, 2), (3.4, 0.85, 2), (0.2, 1.05, 3)];
            for (k, &(dx, q, s)) in fan.iter().enumerate() {
                if k == p.v as usize && id != "garlic" {
                    continue;
                } // each look is missing a different leaf
                let (dx, dy) = (dx * (0.55 + t * 0.45) + p.j(k as i32), -h * (q + p.j(k as i32 + 8) * 0.1));
                match id {
                    "carrot" | "parsnip" => p.frond(CX, gy - 1.0, dx, dy, s.max(2)),
                    "garlic" => {
                        let c = g[s];
                        p.im.thick(CX, gy - 1.0, CX + dx * 0.7, gy + dy * 1.15, 0.7, c);
                        p.im.line((CX + dx * 0.7) as i32, (gy + dy * 1.15) as i32, (CX + dx) as i32, (gy + dy * 0.95) as i32, c)
                    }
                    "potato" | "yam" => p.paddle(CX, gy - 1.0, dx, dy * 0.75, 2.0 + t * 0.8, g[1], s.max(1)),
                    "beet" => {
                        p.leaf(CX, gy - 1.0, dx, dy, 1.4 + t * 0.6, s);
                        p.im.line(CX as i32, G - 1, (CX + dx * 0.6) as i32, (gy + dy * 0.6) as i32, rgb(0xb03458))
                    }
                    "radish" => p.paddle(CX, gy - 1.0, dx * 0.9, dy * 0.7, 1.7 + t * 0.7, rgb(0xb8d088), s.max(1)),
                    _ => p.leaf(CX, gy - 1.0, dx, dy, 1.4 + t * 0.7, s),
                }
            }
            if id == "potato" && t > 0.7 {
                for k in 0..2 {
                    let (x, y) = (CX as i32 + p.j(k) as i32 * 3 + k * 3 - 2, G - 9 - p.pick(k, 3) as i32);
                    p.blossom(x, y, 0xf4eef0)
                }
            }
            if ripe {
                let w = 3.4 + p.j(30) * 0.4;
                p.im.ball(CX + p.j(31) * 0.8, gy, w, 2.8, a);
                if !matches!(id, "potato" | "yam") {
                    p.im.rect(8, G - 3, 4, 1, ramp(b)[2])
                }
            }
        }
        "head" => {
            let s = 2.4 + t * 2.3 + p.j(1) * 0.3;
            match id {
                "artichoke" => {
                    for (k, dx) in [-5.0f32, 5.0, -3.0, 3.4].into_iter().enumerate() {
                        let y = p.j(k as i32);
                        p.leaf(CX, gy - 1.0, dx * (0.6 + t * 0.4), -3.0 - k as f32 - y, 1.3, 1 + k / 2)
                    }
                    let h = 5.0 + t * 8.0;
                    p.im.thick(CX, gy, CX, gy - h, 0.9, g[1]);
                    if t > 0.6 {
                        let c = if ripe { a } else { leafy };
                        let r = ramp(c);
                        let w = if ripe { 3.4 } else { 2.2 };
                        p.im.ball(CX, gy - h, w, w + 0.4, c);
                        for q in 0..3 {
                            for i in 0..3 {
                                p.im.over(8 + i * 2 + q % 2, (gy - h) as i32 - 2 + q * 2, r[if i == 0 { 4 } else { 1 }])
                            }
                        }
                        if ripe {
                            p.im.rect(9, (gy - h - 4.0) as i32, 2, 1, ramp(b)[3])
                        }
                    }
                }
                "bokchoy" => {
                    for (k, dx) in [-4.2f32, 4.2, -2.2, 2.4, 0.1].into_iter().enumerate() {
                        let h = (5.0 + t * 5.0) * (0.75 + k as f32 * 0.07) + p.j(k as i32);
                        let w = ramp(if t > 0.6 { a } else { 0xc8dcb0 });
                        p.im.thick(CX + dx * 0.3, gy - 1.0, CX + dx * 0.7, gy - h * 0.6, 1.1, w[2 + (k > 1) as usize]);
                        let c = g[1 + (k + 1) / 2];
                        p.im.ell(CX + dx, gy - h, 2.2, 2.0, c);
                        p.im.set((CX + dx) as i32 - 1, (gy - h) as i32 - 1, g[4])
                    }
                }
                "frostkale" => {
                    p.im.thick(CX, gy, CX, gy - 3.0, 1.0, rgb(0xa8c0a8));
                    for k in 0..7 {
                        let an = 3.3 + k as f32 / 6.0 * 2.8;
                        let (x, y) = (CX + an.cos() * s * 0.95, gy - 4.0 + an.sin() * s * (1.0 + p.j(k) * 0.12));
                        p.im.ell(x, y, 2.0, 1.8, g[1 + k as usize % 3]);
                        p.im.set(x as i32, y as i32 - 1, g[4]);
                        p.im.set(x as i32 + 1, y as i32, g[1])
                    }
                    p.im.ell(CX, gy - s, 2.4, 2.4, g[3]);
                    p.im.set(9, (gy - s) as i32, g[4]);
                    p.im.set(11, (gy - s) as i32 + 1, g[1])
                }
                "broccoli" => {
                    for (k, dx) in [-5.2f32, 5.2, -3.6, 3.8].into_iter().enumerate() {
                        let y = p.j(k as i32);
                        p.leaf(CX, gy - 1.0, dx * (0.6 + t * 0.4), -3.5 - k as f32 * 1.6 - y, 1.5, 1 + k / 2)
                    }
                    if t > 0.6 {
                        let c = if ripe { a } else { leafy };
                        let r = ramp(c);
                        p.im.rect(9, G - 6, 3, 5, rgb(0xa8c888));
                        for k in 0..5 {
                            let (x, y) =
                                (CX - 3.0 + k as f32 * 1.5, gy - 7.0 - [0.0, 1.6, 2.2, 1.4, 0.0][k as usize] + p.j(k + 20) * 0.5);
                            p.im.ball(x, y, if ripe { 2.1 } else { 1.4 }, if ripe { 1.9 } else { 1.3 }, c);
                            p.im.set(x as i32 - 1, y as i32 - 1, r[4])
                        }
                    }
                }
                "lettuce" | "chicory" => {
                    let c = if ripe { a } else { leafy };
                    let r = ramp(c);
                    let e = ramp(if ripe { b } else { leafy });
                    for k in 0..7 {
                        let an = 3.2 + k as f32 / 6.0 * 3.0;
                        let (x, y) = (CX + an.cos() * s, gy - 2.5 + an.sin() * s * 0.85 + p.j(k) * 0.5);
                        p.im.ell(x, y, 2.0, 1.7, r[1 + k as usize % 2]);
                        p.im.set((x + an.cos()) as i32, (y - 1.0) as i32, e[4]);
                        p.im.set((x + an.cos() * 1.6) as i32, y as i32, e[3])
                    }
                    p.im.ball(CX, gy - s * 0.6, s * 0.66, s * 0.6, c);
                    for (dx, dy) in [(-1, -4), (1, -3), (0, -2), (-2, -1), (2, -1)] {
                        p.im.over(10 + dx, G - 1 + dy, e[4])
                    }
                }
                _ => {
                    for k in 0..7 {
                        let an = 3.3 + k as f32 / 6.0 * 2.7;
                        let q = 1.0 + p.j(k) * 0.12;
                        p.im.ell(
                            CX + an.cos() * s * 0.8 * q,
                            gy - 2.0 + an.sin() * s * 0.65 * q,
                            s * 0.45,
                            s * 0.42,
                            ramp(if ripe { b } else { leafy })[1 + (k % 2) as usize],
                        )
                    }
                    p.im.ball(CX, gy - s * 0.65, s * 0.72, s * 0.7, if ripe { a } else { leafy });
                    if ripe {
                        let r = ramp(b);
                        let l = p.pick(4, 2) as i32;
                        p.im.line(10, G - 6, 10 + l, G - 1, r[2]);
                        p.im.line(10, G - 4, 7, G - 6, r[2]);
                        p.im.line(10, G - 3, 13, G - 5, r[2])
                    }
                }
            }
        }
        "bush" => {
            let s = 2.2 + t * 1.6;
            // where the fruit hangs: each look keeps three or four of these
            let mut spots: Vec<(f32, f32)>;
            match id {
                "strawberry" | "cranberry" | "frostberry" => {
                    // low and spreading
                    for (k, (dx, dy)) in
                        [(-4.0f32, -3.0f32), (4.0, -3.0), (-2.0, -5.0), (2.2, -5.4), (0.0, -7.0)].into_iter().enumerate()
                    {
                        if k == p.v as usize {
                            continue;
                        }
                        let q = 0.6 + t * 0.4;
                        p.paddle(CX, gy - 1.0, dx * q + p.j(k as i32) * 0.6, dy * q, s * 0.72, g[1], 1 + (k + 1) / 2)
                    }
                    spots = vec![(6.0, 30.5), (13.6, 31.0), (10.0, 29.6), (8.0, 26.4), (12.4, 27.0)];
                }
                "pepper" | "eggplant" => {
                    // one upright stem and a few big leaves
                    let h = 6.0 + t * 7.0;
                    p.im.line(10, G, 10, (gy - h) as i32, g[1]);
                    for (k, (dx, q)) in
                        [(-4.6f32, 0.45f32), (4.4, 0.55), (-3.4, 0.8), (3.6, 0.9), (0.0, 1.05)].into_iter().enumerate()
                    {
                        let e = p.j(k as i32 + 3) * 0.6;
                        p.leaf(CX, gy - h * q + 1.0, dx * (0.6 + t * 0.4) + e, -2.6 + e, 1.5, 1 + (k + 1) / 2)
                    }
                    spots = vec![(6.6, 27.6), (13.4, 26.4), (9.6, 23.6), (12.2, 30.0), (7.4, 22.8)];
                }
                "raspberry" => {
                    // arching canes
                    for (k, dx) in [-4.4f32, 4.2, -1.4, 1.8].into_iter().enumerate() {
                        let h = (6.0 + t * 9.0) * (0.8 + p.j(k as i32).abs() * 0.2);
                        let c = rgb(0x9a7a50);
                        p.im.line(CX as i32, G, (CX + dx * 0.7) as i32, (gy - h) as i32, c);
                        p.im.line((CX + dx * 0.7) as i32, (gy - h) as i32, (CX + dx * 1.2) as i32, (gy - h + 3.0) as i32, c);
                        for q in 1..4 {
                            let f = q as f32 / 3.4;
                            p.leaf(
                                CX + dx * 0.7 * f,
                                gy - h * f,
                                if (q + k) % 2 == 0 { 2.8 } else { -2.8 },
                                -1.4,
                                1.0,
                                1 + (q + k) % 3,
                            )
                        }
                    }
                    spots = vec![(5.4, 21.6), (14.6, 21.8), (8.0, 24.6), (12.6, 25.6), (9.6, 20.4)];
                }
                "starfruit" => {
                    // a little tree
                    let h = 7.0 + t * 6.0;
                    p.im.thick(CX, gy, CX + p.j(2) * 0.6, gy - h, 0.9, rgb(0x8a6448));
                    let e = p.j(6);
                    p.clump(&[
                        (CX - 2.6, gy - h + e * 0.6, s * 0.8),
                        (CX + 2.8, gy - h - e * 0.6, s * 0.75),
                        (CX + e * 0.6, gy - h - s, s * 0.8),
                    ]);
                    spots = vec![(6.8, 21.2), (13.6, 21.6), (10.0, 17.4), (10.4, 23.0), (12.8, 18.0)];
                }
                _ => {
                    // woody and rounded, stems showing at the foot
                    for dx in [-2, 0, 2] {
                        p.im.line(10 + dx / 2, G, 10 + dx, G - 4, rgb(0x8a6448))
                    }
                    let e = p.j(6);
                    p.clump(&[
                        (CX - 2.8, gy - s - 1.4 + e * 0.6, s * 0.78),
                        (CX + 2.8, gy - s - 1.4 - e * 0.6, s * 0.76),
                        (CX + e, gy - s * 2.3, s * 0.78),
                    ]);
                    spots = vec![(6.4, 26.4), (13.4, 26.8), (10.0, 22.0), (10.2, 28.2), (12.6, 22.8)];
                }
            }
            spots.remove(p.v as usize);
            if p.v == 2 {
                spots.pop();
            }
            if t > 0.7 && !ripe {
                for &(x, y) in spots.iter().take(3) {
                    p.im.rect(x as i32, y as i32, 2, 2, rgb(0xfff8f0));
                    p.im.set(x as i32, y as i32, rgb(0xf8e080))
                }
            }
            if ripe {
                for (k, (x, y)) in spots.into_iter().enumerate() {
                    let (x, y) = (x + p.j(k as i32 + 50) * 0.6, y + p.j(k as i32 + 60) * 0.6);
                    match id {
                        "pepper" => {
                            let r = ramp(if k == 1 { b } else { a });
                            p.im.poly(&[(x - 1.3, y - 2.0), (x + 1.3, y - 2.0), (x + 0.6, y + 2.6)], r[2]);
                            p.im.set(x as i32 - 1, y as i32 - 1, r[4]);
                            p.im.set(x as i32, y as i32 - 3, g[1])
                        }
                        "eggplant" => {
                            p.im.ball(x, y + 0.6, 1.7, 2.6, a);
                            p.im.set(x as i32 - 1, y as i32, ramp(b)[3]);
                            p.im.rect(x as i32 - 1, y as i32 - 3, 2, 1, g[3])
                        }
                        "strawberry" => {
                            let r = ramp(a);
                            p.im.poly(&[(x - 1.8, y - 1.6), (x + 1.8, y - 1.6), (x, y + 2.0)], r[2]);
                            p.im.set(x as i32 - 1, y as i32 - 1, r[4]);
                            p.im.set(x as i32, y as i32, rgb(b));
                            p.im.rect(x as i32 - 1, y as i32 - 2, 2, 1, g[3])
                        }
                        "starfruit" => {
                            let r = ramp(a);
                            for (dx, dy) in [(0, -2), (-2, 0), (2, 0), (-1, 2), (1, 2)] {
                                p.im.line(x as i32, y as i32, x as i32 + dx, y as i32 + dy, r[3])
                            }
                            p.im.set(x as i32, y as i32, r[4])
                        }
                        "raspberry" => {
                            p.berry(x, y, 1.6, a);
                            p.im.set(x as i32 + 1, y as i32 + 1, ramp(a)[1]);
                            p.im.set(x as i32, y as i32 - 2, g[3])
                        }
                        "blueberry" => {
                            p.berry(x, y, 1.6, a);
                            if k % 2 == 0 {
                                p.berry(x + 2.0, y + 1.0, 1.4, a)
                            }
                        }
                        _ => p.berry(x, y, 1.5, a),
                    }
                }
            }
        }
        "trellis" => {
            let w = ramp(0xb08858);
            let lean = p.pick(1, 3) as i32 - 1;
            // canes: a pair tied at the top, a single stake, or a small frame
            let top = match id {
                "hops" => 3,
                "grape" => 11,
                _ => 9,
            };
            match id {
                "tomato" | "hops" => {
                    for y in top..33 {
                        let x = 10 + (y - 20) * lean / 26;
                        p.im.set(x, y, w[3]);
                        p.im.set(x + 1, y, w[1])
                    }
                }
                "grape" => {
                    for x in [5, 13] {
                        p.im.rect(x, top, 1, 33 - top, w[3]);
                        p.im.rect(x + 1, top, 1, 33 - top, w[1])
                    }
                    for y in [top + 2, top + 9] {
                        p.im.rect(5, y, 10, 1, w[2])
                    }
                }
                _ => {
                    p.im.line(5, G, 11, top, w[3]);
                    p.im.line(6, G, 12, top, w[1]);
                    p.im.line(15, G, 9, top, w[2]);
                    p.im.line(16, G, 10, top, w[1]);
                    p.im.rect(8, top + 2, 5, 1, rgb(0xe0d0a0))
                }
            }
            let reach = 5.0 + t * (gy - top as f32 - 6.0);
            let mut y = 2.0;
            let mut k = 0;
            while y < reach {
                let side = if (k + p.v as i32) % 2 == 0 { -1.0f32 } else { 1.0 };
                let spread = match id {
                    "tomato" | "hops" => 2.6,
                    "grape" => 2.8,
                    _ => 1.0 + 2.8 * (1.0 - y / 26.0),
                };
                let x = CX + 0.5 + side * (spread + p.j(k) * 0.7);
                p.im.line(x as i32, (gy - y) as i32, (CX + 0.5 - side * spread * 0.4) as i32, (gy - y - 3.0) as i32, g[1]);
                p.leaf(x - side * 1.4, gy - y, side * (2.8 + t), -1.6 - p.j(k + 30), 1.5, 1 + (k as usize % 3));
                if k % 2 == 0 {
                    p.leaf(x, gy - y - 1.0, -side * 2.6, -2.4, 1.2, 3)
                }
                y += 3.1;
                k += 1;
            }
            let mut spots = vec![
                (7.0f32, top as f32 + 5.0),
                (13.6, top as f32 + 7.6),
                (8.0, top as f32 + 12.0),
                (13.0, top as f32 + 15.6),
                (7.0, 28.0),
            ];
            if id == "grape" {
                spots.truncate(4)
            }
            spots.remove(p.v as usize % spots.len());
            if t > 0.7 && !ripe {
                for &(x, y) in spots.iter().take(3) {
                    p.im.rect(
                        x as i32,
                        y as i32,
                        2,
                        2,
                        rgb(if matches!(id, "cucumber" | "tomato") { 0xf0d050 } else { 0xf8f4e4 }),
                    )
                }
            }
            if ripe {
                for (k, (x, y)) in spots.into_iter().enumerate() {
                    let (x, y) = (x + p.j(k as i32 + 50) * 0.7, y + p.j(k as i32 + 60));
                    match id {
                        "pea" | "snowpea" => {
                            p.im.thick(x - 0.6, y - 2.0, x + 0.8, y + 2.4, 0.9, ramp(a)[3]);
                            p.im.line(x as i32, y as i32 - 1, x as i32 + 1, y as i32 + 2, ramp(b)[1])
                        }
                        "grape" => {
                            for (dx, dy) in [(-1.3, 0.0), (1.3, 0.2), (0.0, 1.8), (0.2, 3.6)] {
                                p.berry(x + dx, y + dy, 1.4, a)
                            }
                        }
                        "cucumber" => {
                            p.im.thick(x, y - 2.4, x + 0.3, y + 2.6, 1.1, ramp(a)[2]);
                            p.im.line(x as i32 - 1, y as i32 - 2, x as i32 - 1, y as i32 + 1, ramp(b)[3]);
                            p.im.set(x as i32, y as i32 + 3, rgb(0xf0d860))
                        }
                        "hops" => {
                            let r = ramp(a);
                            for q in 0..3 {
                                p.im.rect(
                                    x as i32 - 1 + (q == 2) as i32,
                                    y as i32 - 1 + q,
                                    3 - (q == 2) as i32 * 2,
                                    1,
                                    r[4 - q as usize],
                                )
                            }
                        }
                        _ => {
                            p.berry(
                                x,
                                y,
                                if k == 1 { 1.7 } else { 2.1 },
                                if k == 2 && p.v % 2 == 1 { mix_hex(a, 0xf0b040) } else { a },
                            );
                            p.im.set(x as i32, y as i32 - 2, g[1])
                        }
                    }
                }
            }
        }
        "flower" => {
            let h = 5.0 + t * 9.0;
            // two stems on some, three on others
            let stems: &[(i32, f32)] = [
                &[(10, 0.0), (6, 3.5), (14, 2.5)][..],
                &[(8, 0.5), (13, 3.0)],
                &[(11, 0.0), (6, 1.5), (14, 5.0)],
                &[(7, 3.0), (12, 0.0)],
            ][p.v as usize];
            let stems = if id == "sunflower" { &stems[..1 + (p.v == 3) as usize] } else { stems };
            for (k, &(x, q)) in stems.iter().enumerate() {
                let h = if id == "sunflower" { h * 1.45 } else { h };
                let top = (gy - h + q) as i32;
                let e = p.pick(k as i32, 3) as i32 - 1;
                p.im.line(x, G, x + e, top, g[1]);
                p.leaf(x as f32, gy - 1.5, -2.6, -3.0, 1.0, 2);
                p.leaf(x as f32, gy - 3.0 - p.pick(k as i32 + 4, 3) as f32, 2.8, -2.4, 1.0, 3);
                let (fx, fy) = ((x + e) as f32 + 0.5, top as f32);
                if !ripe {
                    if t > 0.6 {
                        p.im.ball(fx, fy, 1.5, 1.9, a)
                    }
                    continue;
                }
                // no two heads quite the same shade
                let c = mix_hex(a, if (k as u32 + p.v) % 3 == 1 { 0xfff4e0 } else { a });
                let r = ramp(c);
                match id {
                    "tulip" => {
                        p.im.poly(
                            &[
                                (fx - 2.6, fy - 2.6),
                                (fx - 1.0, fy - 1.4),
                                (fx, fy - 3.8),
                                (fx + 1.0, fy - 1.4),
                                (fx + 2.6, fy - 2.6),
                                (fx + 2.0, fy + 1.6),
                                (fx, fy + 2.4),
                                (fx - 2.0, fy + 1.6),
                            ],
                            r[2],
                        );
                        p.im.rect(fx as i32 - 1, fy as i32 - 1, 1, 3, r[4]);
                        p.im.set(fx as i32 + 1, fy as i32, r[1])
                    }
                    "lavender" => {
                        for q in 0..5 {
                            p.im.ball(fx + if q % 2 == 0 { -0.4 } else { 0.5 }, fy - 2.0 + q as f32 * 1.6, 1.4, 1.1, c)
                        }
                    }
                    "snowdrop" => {
                        p.im.line(fx as i32, fy as i32, fx as i32 + 1, fy as i32 - 1, g[2]);
                        p.im.poly(
                            &[(fx + 1.0, fy - 1.0), (fx + 3.0, fy + 3.0), (fx + 1.0, fy + 3.8), (fx - 1.0, fy + 3.0)],
                            r[3],
                        );
                        p.im.set(fx as i32 + 1, fy as i32 + 3, rgb(b))
                    }
                    "sunflower" => {
                        for q in 0..10 {
                            let an = q as f32 * 0.628 + p.j(9);
                            p.im.ell(fx + an.cos() * 3.0, fy + an.sin() * 3.0, 1.2, 1.2, r[2 + (q % 2) as usize])
                        }
                        p.im.ball(fx, fy, 2.0, 2.0, b)
                    }
                    "daffodil" => {
                        for q in 0..6 {
                            let an = q as f32 * 1.047;
                            p.im.ell(fx + an.cos() * 2.2, fy + an.sin() * 2.0, 1.2, 1.1, r[3])
                        }
                        p.im.ball(fx, fy, 1.4, 1.4, b)
                    }
                    "chrysanth" | "dahlia" => {
                        for q in 0..9 {
                            let an = q as f32 * 0.698;
                            p.im.set((fx + an.cos() * 2.8) as i32, (fy + an.sin() * 2.6) as i32, r[2])
                        }
                        p.im.ball(fx, fy, 2.4, 2.2, c);
                        let e = ramp(b);
                        for (dx, dy) in [(-1, -1), (1, -1), (0, 1), (-2, 1), (2, 0)] {
                            p.im.over(fx as i32 + dx, fy as i32 + dy, if id == "dahlia" { e[3] } else { r[4] })
                        }
                        p.im.set(fx as i32, fy as i32, e[2])
                    }
                    "cornflower" => {
                        for q in 0..7 {
                            let an = q as f32 * 0.9;
                            let (dx, dy) = (an.cos() * 2.6, an.sin() * 2.3 - 0.5);
                            p.im.line(fx as i32, fy as i32, (fx + dx) as i32, (fy + dy) as i32, r[2 + (q % 2) as usize])
                        }
                        p.im.set(fx as i32, fy as i32, rgb(b))
                    }
                    "hellebore" => {
                        for q in 0..5 {
                            let an = q as f32 * 1.256 - FRAC_PI_2;
                            p.im.ell(fx + an.cos() * 1.9, fy + 0.5 + an.sin() * 1.7, 1.4, 1.3, r[if q == 0 { 4 } else { 3 }])
                        }
                        p.im.ell(fx, fy + 0.5, 1.0, 0.9, rgb(b));
                        p.im.set(fx as i32, fy as i32, rgb(0xf0e090))
                    }
                    _ => {
                        for q in 0..5 {
                            let an = q as f32 * 1.256 - FRAC_PI_2;
                            p.im.ball(fx + an.cos() * 2.1, fy + an.sin() * 2.1, 1.5, 1.5, c)
                        }
                        p.im.ell(fx, fy, 1.3, 1.3, ramp(b)[3])
                    }
                }
            }
        }
        "stalks" => match id {
            "asparagus" => {
                for (k, x) in [5.6f32, 8.6, 11.4, 14.2].into_iter().enumerate() {
                    if k == p.v as usize {
                        continue;
                    }
                    let h = (4.0 + t * 10.0) * (0.7 + p.j(k as i32).abs() * 0.3);
                    let c = ramp(if t > 0.5 { a } else { leafy });
                    let e = ramp(b);
                    p.im.line(x as i32, G, x as i32, (gy - h) as i32, c[3]);
                    p.im.line(x as i32 + 1, G, x as i32 + 1, (gy - h) as i32, c[1]);
                    p.im.rect(x as i32, (gy - h) as i32 - 2, 2, 3, if t > 0.5 { e[2] } else { c[3] });
                    p.im.set(x as i32, (gy - h) as i32 - 2, c[4]);
                    for q in 1..3 {
                        p.im.set(x as i32 + q % 2, G - (h * q as f32 / 3.0) as i32, e[1])
                    }
                }
            }
            "sprouts" => {
                let h = 6.0 + t * 13.0;
                let e = p.j(2);
                p.im.thick(CX, gy, CX + e * 0.8, gy - h, 1.1, rgb(0xa8b884));
                if t > 0.5 {
                    let mut y = 3.0;
                    let mut k = 0;
                    while y < h - 2.0 {
                        let r = if ripe { 1.7 } else { 1.0 };
                        for x in [-2.0f32, 0.4, 2.4] {
                            if (hash(k, x as i32, p.v)) % 5 == 0 {
                                continue;
                            }
                            p.berry(CX + x + e * 0.5 * y / h, gy - y - (x > 0.0) as i32 as f32, r, if ripe { a } else { leafy })
                        }
                        y += 3.0;
                        k += 1
                    }
                }
                for (k, (dx, dy)) in
                    [(-4.4f32, -1.0f32), (4.4, -1.4), (-2.8, -3.8), (3.0, -4.0), (0.0, -4.8)].into_iter().enumerate()
                {
                    let z = p.j(k as i32 + 7) * 0.6;
                    p.leaf(CX + e * 0.8, gy - h, dx + z, dy, 1.4, 1 + (k + 1) / 2)
                }
            }
            _ => {
                let h = 4.0 + t * 8.0;
                let c = ramp(if t > 0.5 { a } else { leafy });
                for (k, (x, dx)) in [(8.4f32, -3.4f32), (10.0, 0.0), (11.6, 3.4)].into_iter().enumerate() {
                    let h = h * (0.85 + p.j(k as i32) * 0.15);
                    let dx = dx + p.j(k as i32 + 4) * 0.6;
                    p.im.thick(x, gy, x + dx, gy - h, 0.9, c[2]);
                    p.im.line(x as i32, G, (x + dx) as i32, (gy - h) as i32, c[3]);
                    let w = 1.9 + t * 1.0;
                    let y = gy - h;
                    p.im.ell(x + dx, y - 0.6, w, w * 0.9, g[1 + k]);
                    p.im.set((x + dx) as i32 - 1, y as i32 - 2, g[4]);
                    p.im.line((x + dx) as i32, y as i32, (x + dx) as i32, y as i32 - 1, c[2])
                }
            }
        },
        "corn" => {
            let h = 6.0 + t * 20.0 + p.j(1) * 1.5;
            let hh = h as i32;
            p.im.rect(9, G - hh, 2, hh, g[2]);
            p.im.rect(11, G - hh, 1, hh, g[1]);
            let mut y = 3.0;
            let mut s = if p.v % 2 == 0 { 1.0f32 } else { -1.0 };
            let mut k = 0;
            while y < h - 2.0 {
                let l = 4.6 + p.j(k) * 0.8;
                let c = if s > 0.0 { 2 } else { 3 };
                p.leaf(CX + s, gy - y, s * l, -3.4, 1.0, c);
                let g = p.g;
                p.im.line(
                    (CX + s * (l + 1.0)) as i32,
                    (gy - y - 3.0) as i32,
                    (CX + s * (l + 1.0)) as i32,
                    (gy - y - 1.0) as i32,
                    g[c - 1],
                );
                y += 5.4 + p.j(k + 9) * 0.6;
                s = -s;
                k += 1
            }
            if t > 0.7 {
                for i in 0..3 {
                    p.im.line(10, G - hh, 8 + i * 2, G - hh - 3, rgb(0xe8d080))
                }
            }
            if ripe {
                let ears = [(7.6f32, 21.0f32), (13.0, 16.0)];
                for (k, &(x, y)) in ears.iter().enumerate() {
                    if k == 1 && p.v == 3 {
                        continue;
                    }
                    let (x, y) = if p.v % 2 == 1 { (20.0 - x, y + 1.0) } else { (x, y) };
                    p.im.ball(x, y, 1.8, 3.4, a);
                    for q in 0..3 {
                        p.im.over(x as i32 - 1 + q % 2, y as i32 - 2 + q * 2, rgb(0xfff4b0))
                    }
                    p.im.poly(&[(x - 2.0, y + 0.5), (x, y + 4.2), (x + 2.0, y + 0.5), (x, y + 2.0)], g[1])
                }
            }
        }
        "grain" => {
            let h = 5.0 + t * 12.0;
            for k in 0..5 {
                if k == p.v as i32 {
                    continue;
                }
                let x = 6 + k * 2;
                let lean = [-1, 0, 0, 0, 1][k as usize] + p.pick(k, 3) as i32 - 1;
                let lean = if k == 4 {
                    lean.min(0)
                } else if k == 0 {
                    lean.max(-1)
                } else {
                    lean
                };
                let c = if ripe { ramp(if id == "amaranth" { 0x9a8a48 } else { 0xd0a848 }) } else { g };
                let q = h as i32 - p.pick(k + 6, 4) as i32;
                p.im.line(x, G, x + lean, G - q, c[1 + (k % 3) as usize]);
                if k % 2 == 0 {
                    p.im.line(x, G - q / 3, x + if lean < 0 { -2 } else { 2 }, G - q / 3 - 3, c[2])
                }
                if t > 0.7 {
                    let e = ramp(if ripe { a } else { leafy });
                    let fat = (id == "amaranth") as i32;
                    for z in 0..5 {
                        p.im.rect(x + lean - (z % 2) - fat, G - q + z - 1, 2 + fat, 1, e[3 - (z % 2) as usize])
                    }
                    if ripe && fat == 1 {
                        p.im.rect(x + lean, G - q + 4, 1, 2, ramp(b)[2])
                    }
                    if ripe && fat == 0 {
                        p.im.set(x + lean, G - q - 2, e[4])
                    }
                }
            }
        }
        _ => {
            // vines: big leaves close to the ground, and one fruit among them
            let s = 2.4 + t * 1.2;
            let flip = if p.v % 2 == 0 { 1.0f32 } else { -1.0 };
            for (k, (dx, dy)) in [(-4.4f32, -2.0f32), (4.0, -3.0), (0.6, -5.4), (-3.4, -6.0)].into_iter().enumerate() {
                if ripe && k == 2 + (p.v / 2) as usize % 2 {
                    continue;
                }
                let (x, y) =
                    (CX + dx * flip * (0.55 + t * 0.2), gy + dy * (0.6 + t * 0.5) - if id == "courgette" { 1.5 } else { 0.0 });
                p.im.line(CX as i32, G - 1, x as i32, y as i32, g[1]);
                p.im.ell(x, y + 0.6, s * 0.8, s * 0.66, g[1]);
                p.im.ell(x - 0.4, y - 0.1, s * 0.66, s * 0.5, g[2 + k % 2]);
                p.im.line(x as i32, y as i32, x as i32 - 1, y as i32 - 1, g[4]);
                p.im.set(x as i32 + 1, y as i32, g[1]);
            }
            if t > 0.7 {
                let x = CX as i32 - (4.0 * flip) as i32;
                p.im.rect(x, G - 9, 2, 2, rgb(0xf4cc50));
                p.im.set(x + 1, G - 8, rgb(0xd89030))
            }
            if ripe && id == "courgette" {
                let r = ramp(a);
                for (x, y, l) in [(7.0f32, 30.6f32, 6.0f32), (9.0, 27.6, 5.0)].into_iter().take(1 + (p.v != 1) as usize) {
                    let (x0, x1) = if flip > 0.0 { (x, x + l) } else { (20.0 - x, 20.0 - x - l) };
                    p.im.thick(x0, y, x1, y + 0.8, 1.5, r[2]);
                    p.im.line(x0 as i32, y as i32 - 1, x1 as i32, y as i32 - 1, ramp(b)[3]);
                    p.im.rect(x1 as i32, y as i32 - 1, 2, 2, rgb(0xf4cc50))
                }
            } else if ripe {
                let r = ramp(a);
                let (w, h) = (4.6 + p.j(1) * 0.4, 4.0 + p.j(2) * 0.4);
                let x = CX + flip * 0.5;
                p.im.ball(x, gy - 3.4, w, h, a);
                for dx in [-3, -1, 2, 4] {
                    p.im.line(
                        x as i32 + dx,
                        G - 6 + (dx.abs() > 2) as i32,
                        x as i32 + dx,
                        G - 1,
                        if id == "pumpkin" { r[1] } else { ramp(b)[if dx > 0 { 1 } else { 2 }] },
                    )
                }
                p.im.rect(x as i32 - 3, G - 6, 2, 1, r[4]);
                p.im.rect(x as i32, G - 9, 2, 2, g[1]);
                p.im.set(x as i32 + (2.0 * flip) as i32, G - 9, g[2]);
            }
        }
    }
    p.im.outline();
    p.im
}
/// Three parts of `a` to one of `b`, as plain 0xRRGGBB.
fn mix_hex(a: u32, b: u32) -> u32 {
    [16, 8, 0].iter().map(|k| (((a >> k & 255) * 3 + (b >> k & 255)) / 4) << k).sum()
}
