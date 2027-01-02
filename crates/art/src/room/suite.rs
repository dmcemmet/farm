//! The sets Bram makes for your own house. The cottage set is the furniture everybody has; the other four are drawn
//! here, each with its own wood, cloth and way of finishing a front, so that a room done in one of them hangs together.
use super::*;

#[derive(Clone, Copy, PartialEq)]
enum Make {
    /// Pale birch, turned feet and painted flowers.
    Meadow,
    /// Whitewashed planks, rope and brass.
    Harbour,
    /// Walnut, velvet and a little gilt.
    Manor,
    /// Woven reed in a frame of bog oak.
    Fen,
}
use Make::*;

struct Set {
    make: Make,
    wood: u32,
    /// Frames, feet and edges.
    edge: u32,
    cloth: u32,
    second: u32,
    metal: u32,
}
fn set(style: &str) -> Option<Set> {
    Some(match style {
        "meadow" => Set { make: Meadow, wood: 0xd8bc90, edge: 0xbf9c6c, cloth: 0x88a27c, second: 0xeee2c8, metal: 0xd89080 },
        "harbour" => Set { make: Harbour, wood: 0xd6dcd6, edge: 0x5c7f96, cloth: 0x54809c, second: 0xf0efe4, metal: 0xc8a468 },
        "manor" => Set { make: Manor, wood: 0x70442f, edge: 0x5a3426, cloth: 0x4a6852, second: 0xd8c490, metal: 0xdcb458 },
        "fenland" => Set { make: Fen, wood: 0x5c4c3e, edge: 0x4a3c32, cloth: 0xb07c44, second: 0xdcc890, metal: 0xc07c50 },
        _ => return None,
    })
}

/// Plaited reed: the strands run up one way and then down the other.
fn weave(im: &mut Img, x: i32, y: i32, w: i32, h: i32, c: u32) {
    let c = rgb(c);
    for j in 0..h {
        for i in 0..w {
            let (a, b) = (x + i, y + j);
            let k = if a.div_euclid(5) % 2 == 0 { a + b } else { b - a };
            let seam = if a.rem_euclid(5) == 0 { -0.5 } else { 0.0 };
            im.set(a, b, tone(c, [0.9, 0.2, -0.3, -1.0][k.rem_euclid(4) as usize] + seam))
        }
    }
}
/// A flower and two leaves, as painted on a cupboard door.
fn posy(im: &mut Img, x: i32, y: i32, c: u32) {
    im.rect(x - 1, y, 3, 1, rgb(c));
    im.rect(x, y - 1, 1, 3, rgb(c));
    im.set(x, y, rgb(0xf4dc90));
    im.set(x - 2, y + 2, rgb(0x6c8c5c));
    im.set(x - 1, y + 2, rgb(0x84a470));
    im.set(x + 2, y + 2, rgb(0x6c8c5c));
    im.set(x + 1, y + 2, rgb(0x84a470))
}
/// Blue and white, four pixels to the stripe.
fn striped(im: &mut Img, x: i32, y: i32, w: i32, h: i32, a: u32, b: u32, l: f32) {
    for i in 0..w {
        let c = if (i + 1) / 3 % 2 == 0 { a } else { b };
        im.rect(x + i, y, 1, h, tone(rgb(c), l))
    }
}

impl Set {
    /// Cloth over something soft: what the light does to it, and the pattern of the set.
    fn stuff(&self, im: &mut Img, x: i32, y: i32, w: i32, h: i32, l: f32) {
        match self.make {
            Harbour => striped(im, x, y, w, h, self.cloth, self.second, l),
            Meadow => {
                im.rect(x, y, w, h, tone(rgb(self.cloth), l));
                for j in 0..h {
                    for i in 0..w {
                        if (x + i * 2 + (y + j) * 3).rem_euclid(13) == 0 && (i + j) % 2 == 0 {
                            im.set(x + i, y + j, tone(rgb(self.second), l))
                        }
                    }
                }
            }
            Manor => {
                im.rect(x, y, w, h, tone(rgb(self.cloth), l));
                for j in (2..h - 1).step_by(4) {
                    for i in ((2 + j / 4 % 2 * 3)..w - 1).step_by(6) {
                        im.set(x + i, y + j, tone(rgb(self.cloth), l - 1.8));
                        im.set(x + i, y + j - 1, tone(rgb(self.cloth), l + 1.0))
                    }
                }
            }
            Fen => {
                im.rect(x, y, w, h, tone(rgb(self.cloth), l));
                for i in (1..w).step_by(5) {
                    im.rect(x + i, y, 1, h, tone(rgb(self.second), l - 0.6))
                }
            }
        }
    }
    /// A carcass: the top you look down on and the front you look at.
    fn body(&self, im: &mut Img, x: i32, y: i32, w: i32, d: i32, h: i32) {
        bx(im, x, y, w, d, h, if self.make == Fen { self.edge } else { self.wood });
        match self.make {
            Harbour => {
                // a painted top
                let r = ramp(self.edge);
                im.rect(x, y, w, d, r[3]);
                im.rect(x, y, w, 1, r[4]);
                im.rect(x, y + d - 1, w, 1, r[2])
            }
            Manor => {
                im.rect(x, y + d, w, 1, rgb(self.metal));
                im.rect(x + 2, y + 1, w / 3, 1, tone(rgb(self.wood), 1.6))
            }
            Meadow => im.rect(x, y + d, w, 1, rgb(0xa8bc94)),
            Fen => im.rect(x + 1, y + 1, w - 2, 1, tone(rgb(self.edge), 1.4)),
        }
    }
    /// A door or a drawer front, in the manner of the set. `k` is where its handle goes.
    fn front(&self, im: &mut Img, x: i32, y: i32, w: i32, h: i32, k: (i32, i32)) {
        let r = ramp(self.wood);
        match self.make {
            Meadow => {
                im.rect(x, y, w, h, r[3]);
                im.rect(x, y, w, 1, r[1]);
                im.rect(x, y, 1, h, r[1]);
                im.rect(x + 1, y + h - 1, w - 1, 1, r[4]);
                if h > 9 && w > 7 {
                    im.rect(x + 2, y + 2, w - 4, h - 4, rgb(self.second));
                    im.rect(x + 2, y + 2, w - 4, 1, r[1]);
                    posy(im, x + w / 2, y + h / 2 - 1, self.metal);
                    if h > 15 {
                        posy(im, x + w / 2 - 1, y + h / 2 + 5, 0xe0b868)
                    }
                }
                im.set(x + k.0, y + k.1, rgb(0xc07868));
                im.set(x + k.0, y + k.1 + 1, rgb(0x8c5448))
            }
            Harbour => {
                im.rect(x, y, w, h, r[3]);
                for i in (0..w).step_by(3) {
                    im.rect(x + i, y, 1, h, r[1])
                }
                im.rect(x, y, w, 1, r[1]);
                im.rect(x, y + h - 1, w, 1, r[1]);
                // a loop of rope to pull it by
                im.rect(x + k.0 - 1, y + k.1, 3, 1, rgb(self.metal));
                im.set(x + k.0 - 1, y + k.1 + 1, tone(rgb(self.metal), -1.0));
                im.set(x + k.0 + 1, y + k.1 + 1, tone(rgb(self.metal), -1.0))
            }
            Manor => {
                im.rect(x, y, w, h, r[2]);
                im.rect(x, y, w, 1, r[0]);
                im.rect(x, y, 1, h, r[0]);
                if w > 5 && h > 5 {
                    im.rect(x + 2, y + 2, w - 4, h - 4, r[1]);
                    im.rect(x + 2, y + 2, w - 4, 1, tone(rgb(self.metal), -0.8));
                    im.rect(x + 2, y + h - 3, w - 4, 1, rgb(self.metal));
                    im.rect(x + 2, y + 2, 1, h - 4, tone(rgb(self.metal), -0.8));
                    im.rect(x + w - 3, y + 2, 1, h - 4, rgb(self.metal));
                    if w > 8 && h > 8 {
                        im.rect(x + 4, y + 4, w - 8, h - 8, r[2])
                    }
                }
                im.set(x + k.0, y + k.1, rgb(0xf8e0a0))
            }
            Fen => {
                im.rect(x, y, w, h, ramp(self.edge)[1]);
                weave(im, x + 1, y + 1, w - 2, h - 2, 0xc4a468);
                im.rect(x + 1, y + 1, w - 2, 1, tone(rgb(0xc4a468), -1.8));
                im.rect(x + k.0, y + k.1, 2, 2, rgb(self.metal))
            }
        }
    }
    /// What finishes the top of a tall piece: `w` wide, sitting on row `y`.
    fn crest(&self, im: &mut Img, x: i32, y: i32, w: i32) {
        let (r, m) = (ramp(self.wood), x + w / 2);
        match self.make {
            Meadow => {
                for i in 0..w {
                    let u = (i as f32 + 0.5) / w as f32;
                    let h = ((u * PI).sin() * 4.0).round() as i32;
                    im.rect(x + i, y - h, 1, h + 1, r[3]);
                    im.set(x + i, y - h, r[4])
                }
                posy(im, m, y - 2, self.metal)
            }
            Harbour => {
                let e = ramp(self.edge);
                im.rect(x - 1, y - 1, w + 2, 2, e[3]);
                im.rect(x - 1, y - 1, w + 2, 1, e[4]);
                // a shell somebody brought home
                im.ell(m as f32 + 3.5, y as f32 - 2.5, 2.4, 1.8, rgb(0xf0dcc8));
                im.set(m + 3, y - 3, rgb(0xd0a890));
                im.set(m + 5, y - 2, rgb(0xd0a890))
            }
            Manor => {
                for i in 0..w / 2 - 2 {
                    let h = i * 5 / (w / 2 - 2);
                    for q in [x + i, x + w - 1 - i] {
                        im.rect(q, y - h, 1, h + 1, r[2]);
                        im.set(q, y - h, rgb(self.metal))
                    }
                }
                im.ell(m as f32, y as f32 - 3.0, 1.9, 1.9, rgb(self.metal));
                im.set(m - 1, y - 4, rgb(0xfff0c0))
            }
            Fen => {
                // a ridge of reed, tied down
                weave(im, x, y - 3, w, 4, 0xc4a468);
                im.rect(x, y - 3, w, 1, tone(rgb(0xc4a468), 1.4));
                for i in (2..w).step_by(6) {
                    im.rect(x + i, y - 3, 1, 4, rgb(0x6a4c34))
                }
            }
        }
    }
    /// Feet under a front that ends on row `y`.
    fn feet(&self, im: &mut Img, xs: &[i32], y: i32, h: i32) {
        for &x in xs {
            let r = ramp(self.edge);
            match self.make {
                Meadow => {
                    im.rect(x, y, 3, h, ramp(self.wood)[2]);
                    im.rect(x, y, 1, h, ramp(self.wood)[4]);
                    im.rect(x, y + h / 2, 3, 1, ramp(self.wood)[0])
                }
                Manor => {
                    im.rect(x, y, 3, h, r[2]);
                    im.rect(x, y, 1, h, r[3]);
                    im.rect(x, y + h - 1, 3, 1, rgb(self.metal))
                }
                _ => {
                    im.rect(x, y, 3, h, r[1]);
                    im.rect(x, y, 1, h, r[3])
                }
            }
        }
    }
    fn bed(&self, double: bool, var: u32) -> Img {
        let ww = if double { 34 } else { 20 };
        // the manor's has a half tester, which is taller
        let up = if self.make == Manor { 12 } else { 4 };
        let mut im = Img::new(ww, 47 + up);
        let (r, e) = (ramp(self.wood), ramp(self.edge));
        let top = up;
        // the head
        match self.make {
            Meadow => {
                for x in 2..ww - 2 {
                    let h = (((x as f32 + 0.5) / ww as f32 * PI).sin() * 6.0) as i32;
                    im.rect(x, top + 5 - h, 1, 3, r[3]);
                    im.set(x, top + 5 - h, r[4]);
                    im.set(x, top + 7 - h, r[1])
                }
                for x in (5..ww - 3).step_by(4) {
                    let h = (((x as f32 + 0.5) / ww as f32 * PI).sin() * 6.0) as i32;
                    im.rect(x, top + 8 - h, 2, 6 + h, r[2]);
                    im.rect(x, top + 8 - h, 1, 6 + h, r[4])
                }
                posy(&mut im, ww / 2, top, self.metal)
            }
            Harbour => {
                im.rect(1, top, ww - 2, 14, r[3]);
                for x in (1..ww - 1).step_by(4) {
                    im.rect(x, top, 1, 14, r[1])
                }
                bx(&mut im, 0, top - 2, ww, 2, 2, self.edge);
                im.ell(ww as f32 / 2.0, top as f32 + 6.0, 3.4, 3.4, rgb(self.metal));
                im.ell(ww as f32 / 2.0, top as f32 + 6.0, 2.0, 2.0, r[3])
            }
            Manor => {
                // drawn back at either side, from a rail with a gilt edge
                im.rect(1, 2, ww - 2, 18, tone(rgb(self.cloth), -1.6));
                for x in 1..ww - 1 {
                    let d = (x - 1).min(ww - 2 - x);
                    if d < 7 {
                        let l = [1.0, 0.2, -0.8, 0.6, -0.2, -1.0, 0.4][d as usize];
                        im.rect(x, 3, 1, if d < 4 { 19 } else { 24 - d * 3 }, tone(rgb(self.cloth), l))
                    }
                }
                for x in (8..ww - 8).step_by(5) {
                    im.ell(x as f32 + 1.0, 13.5, 3.0, 4.0, tone(rgb(self.second), -0.6))
                }
                bx(&mut im, 0, 0, ww, 2, 2, self.wood);
                im.rect(0, 2, ww, 1, rgb(self.metal));
                for x in (2..ww - 2).step_by(3) {
                    im.rect(x, 4, 2, 2, tone(rgb(self.cloth), 1.2));
                    im.set(x, 6, rgb(self.metal))
                }
            }
            Fen => {
                for x in 1..ww - 1 {
                    let h = (((x as f32 + 0.5) / ww as f32 * PI).sin() * 7.0) as i32;
                    weave(&mut im, x, top + 5 - h, 1, 10 + h, 0xc4a468);
                    im.rect(x, top + 4 - h, 1, 2, e[3]);
                }
                for k in 1..ww / 6 {
                    im.line(ww / 2, top + 14, k * 6, top + 1, tone(rgb(0xc4a468), -1.4))
                }
            }
        }
        if self.make != Manor {
            for x in [0, ww - 3] {
                post(&mut im, x, top + 2, 3, 13, if self.make == Meadow { self.wood } else { self.edge });
                im.ell(x as f32 + 1.5, top as f32 + 1.0, 1.6, 1.6, e[4])
            }
        }
        let y = top;
        for x in [1, ww - 3] {
            im.rect(x, y + 13, 2, 26, if x == 1 { r[3] } else { r[1] })
        }
        im.rect(3, y + 11, ww - 6, 28, rgb(0xf0e8da));
        for k in 0..if double { 2 } else { 1 } {
            let p = 4 + k * 14;
            im.rect(p, y + 12, 12, 6, rgb(0xfffaf0));
            im.rect(p, y + 17, 12, 1, rgb(0xd4c8bc));
            im.rect(p + 3, y + 14, 4, 1, rgb(0xe8dcd0));
            if self.make == Manor {
                im.rect(p, y + 12, 12, 1, rgb(self.metal))
            }
        }
        // what it's made up with: four ways for every set
        let c = match (self.make, var % 4) {
            (_, 0) => self.cloth,
            (Meadow, 1) => 0xd8a090,
            (Meadow, 2) => 0xe0c070,
            (Meadow, _) => 0xa8bcb4,
            (Harbour, 1) => 0x7ea0a0,
            (Harbour, 2) => 0xc07058,
            (Harbour, _) => 0x40586c,
            (Manor, 1) => 0x8c3f38,
            (Manor, 2) => 0xa88844,
            (Manor, _) => 0x3f5f6c,
            (Fen, 1) => 0x7c8454,
            (Fen, 2) => 0x94543c,
            (Fen, _) => 0x6c7c80,
        };
        let tint = Set { cloth: c, ..*self };
        for (k, l) in [(0, 0.5), (1, 0.1), (2, -0.1), (3, -0.5)] {
            let (a, b) = (1 + k * (ww - 2) / 4, 1 + (k + 1) * (ww - 2) / 4);
            if self.make == Harbour {
                continue;
            }
            tint.stuff(&mut im, a, y + 20, b - a, 20, l)
        }
        if self.make == Harbour {
            for j in 0..20 {
                let b = if j / 3 % 2 == 0 { c } else { self.second };
                for x in 1..ww - 1 {
                    let u = (x as f32 / ww as f32 - 0.5) * 2.0;
                    im.set(x, y + 20 + j, tone(rgb(b), 0.3 - u * 0.6 - if u.abs() > 0.86 { 0.9 } else { 0.0 }))
                }
            }
        }
        if self.make == Fen {
            // squares of knitting
            for j in (0..20).step_by(7) {
                im.rect(1, y + 20 + j, ww - 2, 1, tone(rgb(c), -1.0))
            }
        }
        im.rect(1, y + 19, ww - 2, 3, rgb(if self.make == Manor { self.second } else { 0xf8f0e2 }));
        im.rect(1, y + 22, ww - 2, 1, tone(rgb(c), -1.6));
        // the foot
        self.body(&mut im, 1, y + 38, ww - 2, 2, 6);
        if self.make == Fen {
            weave(&mut im, 4, y + 41, ww - 8, 4, 0xc4a468)
        }
        if self.make == Meadow {
            for x in (7..ww - 4).step_by(10) {
                posy(&mut im, x, y + 42, self.metal)
            }
        }
        for x in [0, ww - 3] {
            post(&mut im, x, y + 36, 3, 11, if self.make == Meadow { self.wood } else { self.edge });
            im.rect(x, y + 35, 3, 1, if self.make == Manor { rgb(self.metal) } else { e[4] })
        }
        edged(im)
    }
    fn table(&self, tw: i32, th: i32, seed: u32) -> Img {
        let mut im = Img::new(tw, th + 9);
        self.feet(&mut im, &[2, tw - 5], th + 1, 7);
        im.rect(5, th, tw - 10, 2, ramp(self.edge)[0]);
        self.body(&mut im, 0, 2, tw, th - 3, 4);
        let r = ramp(self.wood);
        match self.make {
            Harbour => {
                // bare boards, scrubbed
                im.rect(0, 2, tw, th - 3, r[3]);
                for k in 1..th / 5 {
                    im.rect(1, 2 + k * 5, tw - 2, 1, r[1])
                }
                im.rect(0, 2, tw, 1, r[4])
            }
            Meadow => {
                // a cloth with a scalloped hem
                im.rect(1, 2, tw - 2, th + 1, rgb(self.second));
                im.rect(1, th - 1, tw - 2, 1, rgb(0xfffaf0));
                im.rect(1, th, tw - 2, 3, tone(rgb(self.second), -0.9));
                for x in (1..tw - 1).step_by(4) {
                    im.rect(x + 1, th + 3, 2, 1, tone(rgb(self.second), -0.9));
                    im.set(x + 1, th + 1, rgb(self.metal))
                }
                for (x, y) in [(5, 6), (tw - 6, 6), (5, th - 5), (tw - 6, th - 5)] {
                    posy(&mut im, x, y, self.metal)
                }
            }
            Manor => {
                im.rect(2, 4, tw - 4, 1, rgb(self.metal));
                im.rect(2, th - 3, tw - 4, 1, rgb(self.metal));
                im.rect(2, 4, 1, th - 6, rgb(self.metal));
                im.rect(tw - 3, 4, 1, th - 6, rgb(self.metal));
                for i in 0..3 {
                    im.rect(6 + i * 8, 7 + i * 5, 6, 1, r[3])
                }
            }
            Fen => {
                weave(&mut im, 2, 4, tw - 4, th - 7, 0xc4a468);
            }
        }
        let (cx, cy) = (tw as f32 / 2.0, th as f32 / 2.0 + 1.0);
        match seed % 4 {
            0 => {
                im.ell(cx, cy + 1.0, 4.8, 2.6, tone(rgb(self.edge), -0.8));
                im.ell(cx, cy, 4.8, 2.4, rgb(self.second));
                for (x, y, c) in [(-2.0, -1.0, 0xc85040u32), (1.5, -1.0, 0xd8a040), (0.0, -2.6, 0x8aa04c)] {
                    im.ball(cx + x, cy + y, 2.0, 1.9, c)
                }
            }
            1 => self.vase(&mut im, cx as i32, cy as i32 + 2),
            2 => self.light(&mut im, cx as i32, cy as i32 + 3),
            _ => {
                // nothing but a book somebody means to finish
                im.rect(cx as i32 - 5, cy as i32 - 2, 5, 5, rgb(0xf4ead4));
                im.rect(cx as i32, cy as i32 - 2, 5, 5, rgb(0xe4d8bc));
                im.rect(cx as i32, cy as i32 - 2, 1, 5, rgb(0xb0a080));
                for k in 0..2 {
                    im.rect(cx as i32 - 4, cy as i32 - 1 + k * 2, 3, 1, rgb(0xa89880));
                    im.rect(cx as i32 + 1, cy as i32 - 1 + k * 2, 3, 1, rgb(0xa89880))
                }
            }
        }
        // a place laid at each side
        if seed % 4 != 3 {
            for k in 0..th / 16 {
                let y = (k * 16 + 9) as f32;
                for x in [6.5, tw as f32 - 6.5] {
                    im.ell(x, y + 0.8, 3.4, 2.3, tone(rgb(self.edge), -0.5));
                    im.ell(x, y, 3.4, 2.3, rgb(0xf4ece0));
                    im.ell(x, y, 1.8, 1.1, rgb(self.cloth))
                }
            }
        }
        edged(im)
    }
    fn vase(&self, im: &mut Img, x: i32, y: i32) {
        let c = [self.second, self.edge, self.metal, 0x8a6450][self.make as usize];
        pot(im, x - 3, y, c);
        let n: &[(i32, i32, u32)] = match self.make {
            Meadow => &[(-4, -11, 0xe8c868), (0, -13, 0xd89080), (4, -11, 0xf0e8d8)],
            Harbour => &[(-3, -11, 0xf0efe4), (0, -13, 0xb8c8c0), (3, -12, 0xf0efe4)],
            Manor => &[(-3, -11, 0xa84038), (1, -13, 0xc05848), (4, -10, 0xa84038)],
            Fen => &[(-3, -13, 0x8a5c3c), (1, -15, 0x8a5c3c), (4, -12, 0x8a5c3c)],
        };
        for (a, b, c) in n {
            im.line(x, y - 6, x + a, y + b, rgb(0x5c8a50));
            if self.make == Fen {
                im.rect(x + a, y + b, 2, 4, rgb(*c))
            } else {
                im.ell((x + a) as f32 + 0.5, (y + b) as f32, 1.8, 1.6, rgb(*c));
                im.set(x + a, y + b - 1, tone(rgb(*c), 1.6))
            }
        }
    }
    /// A candle, or whatever they light in the evening.
    fn light(&self, im: &mut Img, x: i32, y: i32) {
        match self.make {
            Manor => {
                im.rect(x, y - 9, 1, 8, rgb(self.metal));
                im.rect(x - 4, y - 8, 9, 1, rgb(self.metal));
                im.ell(x as f32 + 0.5, y as f32 - 0.5, 2.6, 1.0, rgb(self.metal));
                for a in [-4, 0, 4] {
                    im.rect(x + a, y - 12, 1, 4, rgb(0xfff4dc));
                    im.set(x + a, y - 13, rgb(0xf8c050))
                }
            }
            Harbour => {
                im.rect(x - 2, y - 8, 5, 7, rgb(0xf8e0a0));
                im.rect(x - 2, y - 8, 1, 7, rgb(self.metal));
                im.rect(x + 2, y - 8, 1, 7, rgb(self.metal));
                im.rect(x - 3, y - 2, 7, 2, rgb(self.metal));
                im.rect(x - 2, y - 10, 5, 2, rgb(self.metal));
                im.set(x, y - 11, rgb(self.metal))
            }
            _ => {
                im.ell(x as f32 + 0.5, y as f32 - 0.5, 3.0, 1.3, rgb(self.edge));
                im.rect(x - 1, y - 7, 3, 6, rgb(0xfff4dc));
                im.rect(x + 1, y - 7, 1, 6, rgb(0xdccdb0));
                im.set(x, y - 9, rgb(0xf8c050));
                im.set(x, y - 8, rgb(0xf09840))
            }
        }
    }
    fn chair(&self, var: u32) -> Img {
        let mut im = Img::new(16, 27);
        let r = ramp(if self.make == Fen { self.edge } else { self.wood });
        let back = |im: &mut Img, x: i32, y: i32, w: i32, h: i32| match self.make {
            Meadow => {
                im.rect(x, y, w, 3, r[3]);
                im.rect(x, y, w, 1, r[4]);
                for i in (1..w - 1).step_by(3) {
                    im.rect(x + i, y + 3, 1, h - 3, r[2])
                }
                im.set(x + w / 2, y + 1, rgb(self.metal))
            }
            Harbour => {
                for k in 0..3 {
                    im.rect(x, y + k * 4, w, 2, r[3]);
                    im.rect(x, y + k * 4 + 1, w, 1, r[1])
                }
            }
            Manor => {
                im.rect(x, y, w, h, r[2]);
                self.stuff(im, x + 1, y + 1, w - 2, h - 2, 0.3);
                im.rect(x, y, w, 1, rgb(self.metal))
            }
            Fen => {
                weave(im, x, y, w, h, 0xc4a468);
                im.rect(x, y, w, 1, r[4])
            }
        };
        let seat = |im: &mut Img, x: i32, y: i32, w: i32| {
            self.stuff(im, x, y, w, 5, 0.6);
            im.rect(x, y + 5, w, 2, r[1]);
            im.rect(x, y + 5, w, 1, r[3])
        };
        match var % 4 {
            // away from us: the back hides the rest
            3 => {
                seat(&mut im, 2, 12, 12);
                back(&mut im, 2, 6, 12, 12);
                for x in [1, 13] {
                    im.rect(x, 5, 2, 21, r[2]);
                    im.rect(x, 5, 1, 21, r[4])
                }
            }
            0 => {
                back(&mut im, 2, 3, 12, 11);
                for x in [1, 13] {
                    im.rect(x, 2, 2, 23, r[2]);
                    im.rect(x, 2, 1, 23, r[4])
                }
                seat(&mut im, 2, 13, 12);
                for x in [2, 12] {
                    im.rect(x, 20, 2, 6, r[1])
                }
            }
            v => {
                im.rect(2, 2, 3, 23, r[2]);
                im.rect(2, 2, 1, 23, r[4]);
                match self.make {
                    Manor => {
                        im.rect(3, 4, 2, 9, rgb(self.cloth));
                        im.rect(2, 1, 3, 1, rgb(self.metal))
                    }
                    Fen => weave(&mut im, 2, 3, 3, 10, 0xc4a468),
                    Meadow => im.set(3, 4, rgb(self.metal)),
                    Harbour => im.rect(2, 2, 3, 1, ramp(self.edge)[3]),
                }
                seat(&mut im, 4, 13, 10);
                for x in [4, 12] {
                    im.rect(x, 20, 2, 6, r[1])
                }
                if v == 2 {
                    im = im.flip()
                }
            }
        }
        edged(im)
    }
    fn armchair(&self, var: u32) -> Img {
        let mut im = Img::new(24, 29);
        let (r, c) = (ramp(if self.make == Fen { 0xc4a468 } else { self.cloth }), rgb(self.cloth));
        let arm = |im: &mut Img, x: i32, y: i32, w: i32, h: i32| match self.make {
            Fen => {
                weave(im, x, y, w, h, 0xc4a468);
                im.rect(x, y, w, 1, r[4])
            }
            Harbour => {
                let p = ramp(self.wood);
                im.rect(x, y, w, h, p[2]);
                im.rect(x, y, w, 2, p[4]);
                im.rect(x + w - 1, y + 2, 1, h - 2, p[1])
            }
            _ => {
                im.rect(x, y, w, h, r[2]);
                im.rect(x, y, w, 3, r[4]);
                im.rect(x + w - 1, y + 3, 1, h - 3, r[1]);
                if self.make == Manor {
                    im.rect(x, y + 3, w, 1, rgb(self.metal))
                }
            }
        };
        let feet = ramp(self.edge)[1];
        match var % 3 {
            1 | 2 => {
                arm(&mut im, 1, 1, 6, 24);
                self.stuff(&mut im, 6, 13, 15, 6, 0.9);
                im.rect(6, 19, 15, 6, if self.make == Fen { r[1] } else { tone(c, -0.4) });
                im.rect(6, 19, 15, 1, tone(c, -1.4));
                arm(&mut im, 8, 8, 13, 5);
                for x in [2, 17] {
                    im.rect(x, 25, 3, 3, feet)
                }
                if var % 3 == 2 {
                    im = im.flip()
                }
            }
            _ => {
                if self.make == Fen {
                    for x in 3..21 {
                        let h = (((x - 3) as f32 / 18.0 * PI).sin() * 4.0) as i32;
                        weave(&mut im, x, 4 - h, 1, 12 + h, 0xc4a468);
                        im.set(x, 4 - h, r[4])
                    }
                } else {
                    self.stuff(&mut im, 3, 2, 18, 13, 0.0);
                    im.rect(3, 1, 18, 2, tone(c, 1.4))
                }
                self.stuff(&mut im, 5, 13, 14, 6, 0.9);
                im.rect(5, 19, 14, 6, tone(c, -0.4));
                im.rect(5, 19, 14, 1, tone(c, -1.4));
                for x in [0, 18] {
                    arm(&mut im, x, 8, 6, 17);
                    im.rect(x + 1, 25, 3, 3, feet)
                }
            }
        }
        edged(im)
    }
    fn sofa(&self) -> Img {
        let mut im = Img::new(36, 30);
        let c = rgb(self.cloth);
        let r = ramp(self.cloth);
        if self.make == Fen {
            weave(&mut im, 2, 2, 32, 14, 0xc4a468);
            im.rect(2, 1, 32, 2, ramp(self.edge)[3])
        } else {
            self.stuff(&mut im, 3, 2, 30, 14, 0.0);
            im.rect(3, 1, 30, 2, tone(c, 1.4));
            if self.make == Manor {
                im.rect(3, 0, 30, 1, rgb(self.metal))
            }
        }
        self.stuff(&mut im, 4, 14, 28, 7, 0.8);
        im.rect(18, 14, 1, 7, r[1]);
        im.rect(4, 21, 28, 4, tone(c, -0.5));
        im.rect(4, 20, 28, 1, r[1]);
        for x in [0, 30] {
            match self.make {
                Fen => {
                    weave(&mut im, x, 8, 6, 17, 0xc4a468);
                    im.rect(x, 8, 6, 2, ramp(self.edge)[3])
                }
                Harbour => {
                    let p = ramp(self.wood);
                    im.rect(x, 8, 6, 17, p[2]);
                    im.rect(x, 8, 6, 2, p[4]);
                    im.rect(x + 5, 10, 1, 15, p[1])
                }
                _ => {
                    im.rect(x, 9, 6, 16, r[2]);
                    im.rect(x, 8, 6, 4, r[4]);
                    im.rect(x + 5, 12, 1, 13, r[1])
                }
            }
            im.rect(x + 1, 25, 3, 4, ramp(self.edge)[1])
        }
        // a cushion
        let k = [self.metal, 0xc07058, self.metal, 0x94543c][self.make as usize];
        im.rect(7, 8, 7, 7, rgb(k));
        im.rect(7, 8, 7, 1, tone(rgb(k), 1.2));
        im.rect(7, 14, 7, 1, tone(rgb(k), -1.4));
        edged(im)
    }
    /// A tall case with shelves.
    fn bookcase(&self, var: u32) -> Img {
        let mut im = Img::new(18, 42);
        self.crest(&mut im, 0, 4, 18);
        self.body(&mut im, 0, 5, 18, 3, 33);
        im.rect(2, 11, 14, 26, rgb(0x3e2e28));
        im.rect(2, 11, 14, 1, rgb(0x2a1e1c));
        let r = ramp(self.wood);
        for k in 0..3 {
            let y = 18 + k * 9;
            let q = var as i32 * 3 + k * 5;
            if (var as i32 + k) % 4 == 3 {
                // something other than books
                match self.make {
                    Meadow => {
                        pot(&mut im, 4, y, self.second);
                        leafy(&mut im, 7.0, y as f32 - 6.5, 3.0, 1.8, 0x6c9450, 3)
                    }
                    Harbour => {
                        im.rect(4, y - 2, 9, 2, rgb(0x8a5c3c));
                        im.line(8, y - 7, 8, y - 2, rgb(0x8a5c3c));
                        im.poly(&[(9.0, y as f32 - 7.0), (12.0, y as f32 - 3.0), (9.0, y as f32 - 3.0)], rgb(0xf0efe4))
                    }
                    Manor => {
                        im.ell(6.5, y as f32 - 3.0, 2.2, 3.0, rgb(0xe8dcc8));
                        im.rect(10, y - 5, 4, 5, rgb(self.metal))
                    }
                    Fen => {
                        weave(&mut im, 4, y - 5, 8, 5, 0xc4a468);
                    }
                }
            } else {
                books(&mut im, 3, y, 12, q)
            }
            im.rect(2, y, 14, 1, r[4]);
            im.rect(2, y + 1, 14, 1, r[1])
        }
        self.feet(&mut im, &[0, 15], 39, 3);
        edged(im)
    }
    fn wardrobe(&self) -> Img {
        let mut im = Img::new(26, 48);
        self.crest(&mut im, 0, 5, 26);
        self.body(&mut im, 0, 5, 26, 4, 35);
        for k in 0..2 {
            self.front(&mut im, 2 + k * 11, 11, 11, 22, (if k == 0 { 9 } else { 1 }, 12))
        }
        self.front(&mut im, 2, 34, 22, 8, (6, 3));
        if self.make != Fen {
            self.front(&mut im, 13, 34, 11, 8, (5, 3));
            self.front(&mut im, 2, 34, 11, 8, (5, 3))
        }
        self.feet(&mut im, &[0, 23], 44, 4);
        edged(im)
    }
    fn drawers(&self, var: u32) -> Img {
        let mut im = Img::new(20, 34);
        self.body(&mut im, 0, 11, 20, 5, 15);
        for k in 0..2 {
            self.front(&mut im, 2, 18 + k * 6, 16, 6, (8, 2))
        }
        self.feet(&mut im, &[0, 17], 31, 3);
        match var % 3 {
            0 => {
                // a glass on a stand
                im.ell(7.0, 6.0, 4.4, 5.4, rgb(self.edge));
                im.ell(7.0, 6.0, 3.2, 4.2, rgb(0xc4dcdc));
                im.line(5, 7, 8, 4, rgb(0xf0fafa));
                im.rect(6, 11, 2, 3, rgb(self.edge));
                im.rect(13, 11, 4, 3, rgb(self.cloth))
            }
            1 => self.vase(&mut im, 9, 15),
            _ => self.light(&mut im, 9, 15),
        }
        edged(im)
    }
    /// One length of worktop. They stand side by side, so there is no line round each.
    fn kitchen(&self, var: u32) -> Img {
        let old = furniture::draw(&Ask { kind: "kitchen", var, season: 0, f: 0, lit: false, style: "cottage" }).unwrap();
        let mut im = Img::new(old.w, old.h);
        im.blit(&old, 0, 0);
        im.rect(1, 22, 14, 13, ramp(self.wood)[2]);
        self.front(&mut im, 1, 23, 14, 12, (if var % 2 == 0 { 11 } else { 2 }, 4));
        im.rect(0, 20, 16, 1, if self.make == Manor { rgb(self.metal) } else { ramp(self.edge)[3] });
        for x in [0, 15] {
            im.rect(x, 21, 1, 15, ramp(self.edge)[1])
        }
        im
    }
    fn dresser(&self) -> Img {
        let mut im = Img::new(34, 42);
        self.crest(&mut im, 2, 5, 30);
        im.rect(2, 6, 30, 16, ramp(self.wood)[1]);
        im.rect(4, 7, 26, 14, tone(rgb(self.wood), -1.9));
        for x in [2, 30] {
            post(&mut im, x, 6, 2, 16, if self.make == Fen { self.edge } else { self.wood })
        }
        let q = [self.second, self.cloth, self.second, self.metal];
        for i in 0..4 {
            let x = 7 + i * 6;
            im.ell(x as f32 + 0.5, 11.0, 2.6, 2.6, rgb(q[i as usize]));
            im.ell(x as f32 + 0.5, 11.0, 1.3, 1.3, tone(rgb(q[i as usize]), -0.9));
            im.set(x - 1, 9, rgb(0xfffaf0))
        }
        im.rect(4, 14, 26, 1, ramp(self.wood)[4]);
        for i in 0..5 {
            im.rect(6 + i * 5, 16, 3, 4, rgb(q[(i as usize + 1) % 4]));
            im.rect(6 + i * 5, 16, 3, 1, rgb(0xfff4e0))
        }
        self.body(&mut im, 0, 21, 34, 5, 13);
        for k in 0..3 {
            self.front(&mut im, 2 + k * 10, 28, 10, 10, (if k == 1 { 5 } else { 8 - k * 3 }, 4))
        }
        self.feet(&mut im, &[0, 31], 39, 3);
        edged(im)
    }
    fn desk(&self) -> Img {
        let mut im = Img::new(34, 32);
        self.feet(&mut im, &[1, 11, 20, 30], 24, 8);
        self.body(&mut im, 0, 10, 34, 8, 4);
        self.front(&mut im, 2, 20, 12, 7, (6, 3));
        self.front(&mut im, 20, 20, 12, 7, (6, 3));
        // paper, ink and something to see by
        im.rect(12, 11, 8, 5, rgb(0xfff8e8));
        for k in 0..2 {
            im.rect(13, 12 + k * 2, 5, 1, rgb(0xa89880))
        }
        im.line(20, 13, 23, 7, rgb(0xf0efe4));
        im.rect(19, 12, 3, 3, rgb(0x3c4448));
        self.light(&mut im, 28, 15);
        books(&mut im, 2, 15, 7, 3 + self.make as i32);
        edged(im)
    }
    fn nightstand(&self) -> Img {
        let mut im = Img::new(16, 37);
        self.body(&mut im, 1, 18, 14, 5, 11);
        self.front(&mut im, 2, 25, 12, 8, (6, 3));
        self.feet(&mut im, &[1, 12], 34, 3);
        self.shade(&mut im, 8, 21, 0);
        edged(im)
    }
    /// A lamp on a foot `h` pixels above the shade's own stem, standing at `y`.
    fn shade(&self, im: &mut Img, x: i32, y: i32, h: i32) {
        let t = y - h;
        im.rect(x - 1, t - 8, 2, 8 + h, rgb(if self.make == Manor { self.metal } else { self.edge }));
        im.rect(x - 1, t - 8, 1, 8 + h, tone(rgb(self.metal), 0.6));
        im.ell(x as f32, y as f32 - 0.5, 3.4, 1.4, rgb(self.edge));
        let g = match self.make {
            Meadow => 0xf4e2b4,
            Harbour => 0xf8ecc8,
            Manor => 0xa8c49c,
            Fen => 0xe8c070,
        };
        let (tx, by) = (x as f32, t as f32 - 7.0);
        match self.make {
            // a storm lantern; a glass dome; a woven cone
            Harbour => {
                im.rect(x - 4, t - 17, 8, 10, rgb(g));
                for a in [-4, -1, 3] {
                    im.rect(x + a, t - 17, 1, 10, rgb(self.metal))
                }
                im.rect(x - 5, t - 18, 10, 2, rgb(self.metal));
                im.rect(x - 5, t - 8, 10, 2, rgb(self.metal))
            }
            Manor => {
                im.ell(tx, by - 1.0, 6.4, 5.4, rgb(g));
                im.rect(x - 7, t - 7, 14, 6, 0);
                im.ell(tx - 2.0, by - 3.0, 2.0, 1.6, rgb(0xe4f0d4));
                im.rect(x - 7, t - 8, 14, 1, rgb(self.metal));
                im.rect(x - 1, t - 7, 2, 7, rgb(self.metal))
            }
            _ => {
                im.poly(&[(tx - 3.0, by - 10.0), (tx + 3.0, by - 10.0), (tx + 6.5, by), (tx - 6.5, by)], rgb(g));
                im.rect(x - 6, t - 8, 12, 1, tone(rgb(g), -1.2));
                if self.make == Fen {
                    for k in [3, 6] {
                        im.rect(x - 5 + (6 - k) / 3, t - 8 - k, 10 - (6 - k) / 3 * 2, 1, tone(rgb(g), -1.0))
                    }
                } else {
                    im.set(x - 3, t - 10, rgb(self.metal));
                    im.set(x, t - 12, rgb(self.metal));
                    im.set(x + 3, t - 10, rgb(self.metal))
                }
            }
        }
    }
    fn small(&self, var: u32) -> Img {
        let mut im = Img::new(18, 32);
        let r = ramp(self.edge);
        match self.make {
            Fen => {
                weave(&mut im, 3, 17, 12, 13, 0xc4a468);
                im.rect(3, 29, 12, 1, r[1])
            }
            Harbour => {
                // a cask end on trestles
                for (a, b) in [(4, 2), (13, 15)] {
                    im.thick(a as f32, 18.0, b as f32, 30.0, 1.2, r[2])
                }
                im.rect(4, 24, 10, 1, r[3])
            }
            _ => {
                im.rect(8, 17, 2, 11, r[2]);
                im.rect(8, 17, 1, 11, r[4]);
                im.ell(9.0, 29.0, 4.5, 1.7, r[1])
            }
        }
        let t = ramp(self.wood);
        im.ell(9.0, 17.0, 7.5, 3.8, t[1]);
        im.ell(9.0, 15.5, 7.5, 3.6, t[3]);
        im.ell(8.0, 14.8, 5.5, 2.2, t[4]);
        if self.make == Manor {
            im.ell(9.0, 15.3, 5.8, 2.6, rgb(self.metal));
            im.ell(9.0, 15.3, 5.0, 2.0, t[3])
        }
        match var % 3 {
            0 => {
                im.ell(7.0, 13.5, 3.0, 2.6, rgb(self.cloth));
                im.rect(10, 12, 2, 1, rgb(self.cloth));
                im.ell(6.4, 12.6, 1.6, 1.1, tone(rgb(self.cloth), 1.6));
                im.rect(12, 14, 3, 2, rgb(0xf8f4ec))
            }
            1 => self.vase(&mut im, 9, 16),
            _ => self.light(&mut im, 9, 17),
        }
        edged(im)
    }
    fn lamp(&self) -> Img {
        let mut im = Img::new(18, 46);
        self.shade(&mut im, 9, 44, 18);
        edged(im)
    }
    fn plant(&self, var: u32) -> Img {
        // the cottage's greenery, in a pot of its own
        let old = plant(var, "cottage");
        let mut im = Img::new(old.w, old.h);
        im.blit(&old, 0, 0);
        let (x, y) = (4, 25);
        let c = [0xe8dcc4, self.edge, self.cloth, 0xc4a468][self.make as usize];
        let r = ramp(c);
        for j in 0..11 {
            for i in 0..im.w {
                im.set(i, y + 1 + j, 0)
            }
        }
        for j in 0..9 {
            let k = if self.make == Manor || self.make == Fen { j / 7 } else { j / 4 };
            let w = 14 - k * 2;
            if self.make == Fen {
                weave(&mut im, x + k, y + 1 + j, w, 1, c)
            } else {
                im.rect(x + k, y + 1 + j, w, 1, r[2]);
                im.rect(x + k, y + 1 + j, 4, 1, r[3]);
                im.rect(x + k + w - 3, y + 1 + j, 3, 1, r[1])
            }
        }
        im.rect(x - 1, y, 16, 2, r[4]);
        im.rect(x - 1, y + 2, 16, 1, r[1]);
        match self.make {
            Meadow => posy(&mut im, x + 7, y + 5, self.metal),
            Harbour => im.rect(x + 1, y + 5, 12, 1, rgb(self.second)),
            Manor => im.rect(x, y + 4, 14, 1, rgb(self.metal)),
            Fen => im.rect(x, y + 4, 14, 1, rgb(self.edge)),
        }
        for j in 0..11 {
            for i in 0..im.w {
                if im.on(i, y + 1 + j) && (!im.on(i - 1, y + 1 + j) || !im.on(i + 1, y + 1 + j)) {
                    im.set(i, y + 1 + j, ink(c))
                }
            }
        }
        im.outline();
        im
    }
    fn hung(&self, kind: &str, var: u32, f: u8) -> Option<Img> {
        let mut im;
        let e = ramp(self.edge);
        match kind {
            "wallshelf" => {
                im = Img::new(16, 24);
                let y = 15;
                match var % 3 {
                    0 => books(&mut im, 2, y, 11, 4 + self.make as i32),
                    1 => {
                        pot(&mut im, 2, y, self.second);
                        leafy(&mut im, 5.0, 7.0, 3.6, 2.4, 0x6c9450, 2);
                        jar(&mut im, 10, y, 6, self.cloth)
                    }
                    _ => {
                        for (i, c) in [self.cloth, self.metal, self.second].into_iter().enumerate() {
                            jar(&mut im, 1 + i as i32 * 5, y, 5 + i as i32 % 2 * 2, c)
                        }
                    }
                }
                let r = ramp(self.wood);
                im.rect(0, y, 16, 2, r[3]);
                im.rect(0, y + 2, 16, 1, r[1]);
                for x in [2, 12] {
                    im.rect(x, y + 3, 2, 3, e[2])
                }
                match self.make {
                    Harbour => {
                        for x in [0, 15] {
                            im.rect(x, 2, 1, y - 2, rgb(self.metal))
                        }
                    }
                    Manor => im.rect(0, y + 1, 16, 1, rgb(self.metal)),
                    _ => {}
                }
            }
            "mirror" => {
                im = Img::new(16, 26);
                let (rx, ry) = match self.make {
                    Harbour => (7.0, 7.0),
                    Manor => (6.0, 9.5),
                    _ => (6.4, 8.4),
                };
                let g = if self.make == Manor { self.metal } else { self.edge };
                im.ell(8.0, 12.0, rx + 1.0, ry + 1.0, rgb(g));
                im.ell(7.6, 11.5, rx, ry, tone(rgb(g), 1.2));
                im.ell(8.0, 12.0, rx - 1.0, ry - 1.0, rgb(0xa8c8cc));
                im.ell(7.0, 10.0, rx - 3.0, ry - 4.0, rgb(0xd4e8e8));
                match self.make {
                    Meadow => posy(&mut im, 8, 3, self.metal),
                    Harbour => {
                        for (x, y) in [(1, 12), (15, 12), (8, 5), (8, 19)] {
                            im.rect(x - 1, y - 1, 2, 3, rgb(self.metal))
                        }
                    }
                    Manor => im.ell(8.0, 2.0, 2.4, 1.6, rgb(0xf8e0a0)),
                    Fen => {
                        for k in 0..12 {
                            let a = k as f32 / 12.0 * TAU;
                            im.rect((8.0 + a.cos() * 7.4) as i32, (12.0 + a.sin() * 9.2) as i32, 1, 2, rgb(0xc4a468))
                        }
                    }
                }
            }
            "painting" => {
                im = Img::new(18, 24);
                let g = if self.make == Manor { self.metal } else { self.edge };
                bx(&mut im, 1, 4, 16, 1, 14, g);
                im.rect(1, 4, 16, 15, ramp(g)[2]);
                im.rect(1, 4, 16, 1, ramp(g)[4]);
                im.rect(1, 18, 16, 1, ramp(g)[0]);
                scene_in(&mut im, 3, 6, 12, 10, var)
            }
            "wallclock" => {
                im = Img::new(14, 28);
                let s = [0, 1, 0, -1][f as usize % 4];
                match self.make {
                    Harbour => {
                        // off a ship, and still right
                        im.ell(7.0, 11.0, 6.4, 6.4, rgb(self.metal));
                        im.ell(6.6, 10.6, 5.4, 5.4, tone(rgb(self.metal), 1.4))
                    }
                    Meadow => {
                        im.poly(&[(7.0, 1.0), (13.0, 7.0), (1.0, 7.0)], rgb(self.cloth));
                        im.rect(2, 7, 10, 11, ramp(self.wood)[2]);
                        im.rect(2, 7, 1, 11, ramp(self.wood)[4])
                    }
                    _ => {
                        post(&mut im, 1, 3, 12, 21, if self.make == Fen { self.edge } else { self.wood });
                        im.rect(4, 16, 6, 7, rgb(0x2a201c))
                    }
                }
                let r = if self.make == Harbour { 4.6 } else { 3.8 };
                im.ell(7.0, 11.0, r, r, rgb(0xf4ecd8));
                im.line(7, 11, 7, 9, rgb(0x3a2828));
                im.line(7, 11, 9, 12, rgb(0x3a2828));
                if self.make != Harbour {
                    im.line(7, 17, 7 + s, 21, rgb(self.metal));
                    im.ell(7.0 + s as f32, 21.5, 1.5, 1.5, rgb(self.metal))
                }
            }
            "sconce" => {
                im = Img::new(14, 24);
                match self.make {
                    Harbour => {
                        im.rect(5, 2, 4, 3, rgb(self.metal));
                        im.rect(3, 5, 8, 10, rgb(0xf8e4b0));
                        for x in [3, 6, 10] {
                            im.rect(x, 5, 1, 10, rgb(self.metal))
                        }
                        im.rect(2, 15, 10, 2, rgb(self.metal))
                    }
                    Manor => {
                        im.ell(7.0, 17.0, 3.0, 4.0, rgb(self.metal));
                        im.rect(2, 15, 10, 1, rgb(self.metal));
                        for x in [2, 11] {
                            im.rect(x, 9, 1, 6, rgb(0xfff4dc));
                            im.set(x, 8, rgb(0xf8c050));
                            im.set(x, 7, rgb(0xf8e0a0))
                        }
                    }
                    _ => {
                        im.rect(5, 15, 4, 6, e[2]);
                        let g = if self.make == Fen { 0xe8c070 } else { 0xf4e2b4 };
                        im.poly(&[(4.0, 5.0), (10.0, 5.0), (12.5, 15.0), (1.5, 15.0)], rgb(g));
                        im.rect(2, 14, 11, 1, tone(rgb(g), -1.4));
                        if self.make == Meadow {
                            posy(&mut im, 7, 9, self.metal)
                        }
                    }
                }
            }
            "tapestry" => {
                im = Img::new(18, 30);
                im.rect(0, 1, 18, 2, e[3]);
                im.rect(0, 2, 18, 1, e[1]);
                let c = [self.cloth, self.metal, self.second][var as usize % 3];
                let d = [self.second, self.cloth, self.edge][var as usize % 3];
                im.rect(2, 3, 14, 20, rgb(c));
                im.rect(2, 3, 1, 20, tone(rgb(c), 0.9));
                im.rect(15, 3, 1, 20, tone(rgb(c), -1.0));
                match self.make {
                    Meadow => {
                        im.line(9, 21, 9, 9, rgb(0x6c8c5c));
                        for (x, y) in [(9, 8), (5, 12), (13, 13), (6, 18), (12, 19)] {
                            im.line(9, y + 3, x, y + 1, rgb(0x6c8c5c));
                            posy(&mut im, x, y, if c == self.metal { 0xf4ead4 } else { 0xd89080 })
                        }
                    }
                    Harbour => {
                        for k in 0..3 {
                            for x in 3..15 {
                                let y = 8 + k * 5 + ((x as f32 * 0.9).sin() * 1.4) as i32;
                                im.rect(x, y, 1, 2, rgb(d))
                            }
                        }
                    }
                    Manor => {
                        // the lamp of the town
                        im.poly(&[(9.0, 6.0), (13.0, 11.0), (9.0, 19.0), (5.0, 11.0)], rgb(d));
                        im.ell(9.0, 11.5, 2.0, 2.4, rgb(self.metal));
                        im.rect(2, 21, 14, 1, rgb(self.metal))
                    }
                    Fen => {
                        for k in 0..4 {
                            for x in 2..16i32 {
                                let y = 6 + k * 4 + (x % 6 - 3).abs();
                                im.set(x, y, rgb(d));
                                im.set(x, y + 1, tone(rgb(d), -0.8))
                            }
                        }
                    }
                }
                for x in (2..16).step_by(2) {
                    im.rect(x, 23, 1, 3, tone(rgb(c), -0.5))
                }
            }
            _ => return None,
        }
        Some(edged(im))
    }
}

/// A picture to hang: the sea, the hills, a bowl of something, a cat, the tower, a moth.
fn scene_in(im: &mut Img, x: i32, y: i32, w: i32, h: i32, var: u32) {
    let fill = |im: &mut Img, c: u32| im.rect(x, y, w, h, rgb(c));
    match var % 6 {
        0 => {
            fill(im, 0xbcd4dc);
            im.rect(x, y + 5, w, h - 5, rgb(0x6c98a8));
            im.rect(x, y + 7, w, 1, rgb(0xa4c4cc));
            im.rect(x + 4, y + 5, 5, 1, rgb(0x7a5038));
            im.poly(
                &[(x as f32 + 6.0, y as f32 + 1.0), (x as f32 + 9.0, y as f32 + 5.0), (x as f32 + 6.0, y as f32 + 5.0)],
                rgb(0xfaf2e0),
            )
        }
        1 => {
            fill(im, 0xe4dcb8);
            for i in 0..w {
                let a = ((i as f32 * 0.5).sin() * 1.6) as i32;
                im.rect(x + i, y + 5 + a, 1, h - 5 - a, rgb(0x9cb480));
                let b = ((i as f32 * 0.4 + 2.0).sin() * 1.3) as i32;
                im.rect(x + i, y + 7 + b, 1, h - 7 - b, rgb(0x7c9c64))
            }
            im.ell(x as f32 + 9.0, y as f32 + 2.5, 1.6, 1.6, rgb(0xf0b868))
        }
        2 => {
            fill(im, 0x6c5844);
            im.ell(x as f32 + 6.0, y as f32 + 7.0, 4.4, 2.0, rgb(0xe8dcc8));
            for (a, b, c) in [(4.0, 5.0, 0xc85040u32), (7.0, 5.0, 0xd8a040), (5.6, 3.2, 0x8aa04c)] {
                im.ell(x as f32 + a, y as f32 + b, 1.8, 1.8, rgb(c))
            }
        }
        3 => {
            fill(im, 0xd8b88c);
            im.ell(x as f32 + 6.0, y as f32 + 7.5, 3.4, 3.0, rgb(0x4c4440));
            im.ell(x as f32 + 6.0, y as f32 + 4.0, 2.4, 2.0, rgb(0x4c4440));
            for a in [4, 7] {
                im.rect(x + a, y + 1, 1, 2, rgb(0x4c4440));
                im.set(x + a, y + 4, rgb(0xe8d060))
            }
        }
        4 => {
            fill(im, 0x506878);
            im.rect(x, y + 8, w, 2, rgb(0x3c5048));
            im.rect(x + 5, y + 3, 3, 6, rgb(0xd8ccb8));
            im.rect(x + 5, y + 2, 3, 2, rgb(0xf8d878));
            im.set(x + 6, y + 1, rgb(0xfff0c0));
            for (a, b) in [(1, 2), (10, 1), (9, 5), (3, 5)] {
                im.set(x + a, y + b, rgb(0xe8e4d0))
            }
        }
        _ => {
            fill(im, 0xefe4cc);
            for s in [-1.0, 1.0] {
                im.ell(x as f32 + 6.0 + s * 2.6, y as f32 + 4.0, 2.6, 2.2, rgb(0xb89868));
                im.ell(x as f32 + 6.0 + s * 2.0, y as f32 + 7.0, 1.8, 1.4, rgb(0x94744c));
                im.set((x as f32 + 6.0 + s * 2.8) as i32, y + 4, rgb(0x5a4030))
            }
            im.rect(x + 6, y + 2, 1, 6, rgb(0x5a4030))
        }
    }
}

/// A rug `w` by `h` tiles, in the manner of a set.
pub fn rug(style: &str, w: i32, h: i32) -> Img {
    let (ww, hh) = (w * 16, h * 16);
    let mut im = Img::new(ww, hh);
    let (a, b, c, d) = match style {
        "meadow" => (0x8ca682u32, 0xf0e6cc, 0x6c8a68, 0xd89080u32),
        "harbour" => (0x54809c, 0xeeece0, 0x3c6078, 0xc07058),
        "manor" => (0x38624e, 0xd8bc74, 0x284a3c, 0x944840),
        "fenland" => (0xc4a468, 0xe4d09c, 0x94743c, 0x7c8454),
        _ => (0xc06848, 0xf4dca8, 0x94483a, 0xd8a860),
    };
    let (cx, cy) = (ww as f32 / 2.0, hh as f32 / 2.0);
    for y in 0..hh {
        for x in 0..ww {
            let e = x.min(ww - 1 - x).min(y).min(hh - 1 - y);
            let knot = if (x + y) % 2 == 0 { 0.0 } else { -0.3 };
            let (qx, qy) = (((x - ww / 2).rem_euclid(16) - 8).abs(), ((y - hh / 2).rem_euclid(16) - 8).abs());
            let p = match style {
                "harbour" => {
                    // stripes across, in a plain border
                    let k = if ww >= hh { x } else { y };
                    if e < 2 {
                        c
                    } else if k / 4 % 4 == 0 {
                        b
                    } else if k / 4 % 4 == 2 && k % 4 == 1 {
                        d
                    } else {
                        a
                    }
                }
                "meadow" => {
                    if e == 2 {
                        b
                    } else if e < 2 {
                        c
                    } else if qx + qy < 2 {
                        0xf4dc90
                    } else if qx + qy < 4 && (qx == 0 || qy == 0 || qx + qy == 3) {
                        d
                    } else if qx + qy == 5 && qx > qy {
                        c
                    } else {
                        a
                    }
                }
                "manor" => {
                    let u = (((x as f32 + 0.5 - cx) / (cx - 6.0)).powi(2) + ((y as f32 + 0.5 - cy) / (cy - 5.0)).powi(2)).sqrt();
                    if e == 1 || e == 4 {
                        b
                    } else if e < 4 {
                        if (x + y * 3) % 5 == 0 {
                            b
                        } else {
                            d
                        }
                    } else if (u - 0.86).abs() < 0.06 {
                        b
                    } else if u < 0.34 {
                        if (u - 0.26).abs() < 0.05 {
                            b
                        } else {
                            d
                        }
                    } else if u < 0.86 {
                        if (x * 2 + y * 3) % 11 == 0 {
                            b
                        } else {
                            a
                        }
                    } else {
                        c
                    }
                }
                "fenland" => {
                    // plaited, round and round from the middle
                    if e < 1 {
                        c
                    } else {
                        match (e / 3 % 3, (x + y) / 3 % 2) {
                            (0, 0) => a,
                            (0, _) => b,
                            (1, _) => d,
                            (_, 0) => b,
                            _ => a,
                        }
                    }
                }
                _ => {
                    let q = qx + qy;
                    if e == 0 {
                        b
                    } else if e == 2 || e == 3 {
                        b
                    } else if e < 5 {
                        a
                    } else if q < 3 || q == 6 {
                        b
                    } else if q < 6 {
                        c
                    } else {
                        a
                    }
                }
            };
            im.set(x, y, tone(rgb(p), knot + if y == hh - 1 { -1.0 } else { 0.0 }))
        }
    }
    // a fringe at the ends
    if !matches!(style, "fenland") {
        let long = ww >= hh;
        for k in (0..if long { hh } else { ww }).step_by(2) {
            if long {
                im.set(0, k, 0);
                im.set(ww - 1, k, 0)
            } else {
                im.set(k, 0, 0);
                im.set(k, hh - 1, 0)
            }
        }
    }
    im
}

/// The pieces that come by themselves.
fn single(ask: &Ask) -> Option<Img> {
    let mut im;
    match ask.kind {
        "fishtank" => {
            im = Img::new(32, 34);
            bx(&mut im, 1, 20, 30, 3, 10, OAK);
            for k in 0..2 {
                panel(&mut im, 3 + k * 13, 24, 13, 8, OAK, Some((if k == 0 { 10 } else { 2 }, 3)))
            }
            im.rect(2, 3, 28, 18, rgb(0x6fa4b0));
            im.rect(3, 5, 26, 4, rgb(0x94c0c8));
            im.rect(3, 17, 26, 3, rgb(0xd0b888));
            for x in [5, 9, 24] {
                let s = (ask.f as i32 + x) % 2;
                im.line(x, 17, x + s, 11, rgb(0x5c8c58));
                im.line(x + 1, 17, x + 2 - s, 12, rgb(0x78a868))
            }
            im.ell(18.0, 16.5, 3.0, 1.8, rgb(0x7c7c78));
            let t = ask.f as i32 % 4;
            for (x, y, c, l) in [(8 + t, 9, 0xe08848u32, false), (22 - t, 12, 0xe8d070, true), (14 + t / 2, 14, 0xc85848, false)]
            {
                im.ell(x as f32, y as f32, 2.2, 1.3, rgb(c));
                let tail = if l { x + 3 } else { x - 3 };
                im.rect(tail, y - 1, 1, 3, rgb(c));
                im.set(if l { x - 1 } else { x + 1 }, y - 1, rgb(0x2a2420))
            }
            im.rect(4, 6, 1, 9, rgb(0xd8f0f0));
            im.rect(1, 2, 30, 2, ramp(OAK)[3]);
            im.rect(1, 20, 30, 1, ramp(OAK)[1]);
            for x in [1, 30] {
                im.rect(x, 3, 1, 18, ramp(OAK)[2])
            }
        }
        "piano" => {
            im = Img::new(34, 38);
            let c = 0x6a4230;
            bx(&mut im, 1, 2, 32, 4, 17, c);
            im.rect(5, 9, 24, 7, ramp(c)[1]);
            im.rect(5, 9, 24, 1, rgb(0xb89050));
            im.rect(11, 7, 12, 8, rgb(0xf8f0dc));
            for k in 0..3 {
                im.rect(12, 9 + k * 2, 4, 1, rgb(0x9a8c78));
                im.rect(18, 9 + k * 2, 4, 1, rgb(0x9a8c78))
            }
            im.rect(0, 20, 34, 2, ramp(c)[4]);
            im.rect(2, 22, 30, 4, rgb(0xfaf4e4));
            for x in (2..32).step_by(3) {
                im.rect(x, 22, 1, 4, rgb(0xc8bca8));
                if x % 7 != 2 {
                    im.rect(x + 1, 22, 1, 2, rgb(0x2e2624))
                }
            }
            bx(&mut im, 0, 25, 34, 1, 2, c);
            im.rect(3, 28, 28, 8, ramp(c)[1]);
            im.rect(3, 28, 28, 1, ramp(c)[0]);
            for x in [1, 30] {
                im.rect(x, 27, 3, 10, ramp(c)[2]);
                im.rect(x, 27, 1, 10, ramp(c)[3])
            }
            for x in [15, 18] {
                im.rect(x, 35, 2, 2, rgb(0xd0a858))
            }
            // what has ended up on top of it
            im.rect(4, 0, 4, 4, rgb(0xb08c4c));
            im.rect(5, 1, 2, 2, rgb(0xd8c8b0));
            jar(&mut im, 25, 4, 3, 0x6c9088)
        }
        "bathtub" => {
            im = Img::new(34, 28);
            let r = ramp(0xbc7850);
            im.ell(17.0, 15.0, 16.0, 8.0, r[1]);
            im.rect(2, 10, 30, 8, r[2]);
            im.ell(17.0, 17.0, 15.0, 7.0, r[2]);
            im.ell(13.0, 16.0, 9.0, 5.0, r[3]);
            im.ell(17.0, 9.0, 16.0, 5.0, r[4]);
            im.ell(17.0, 9.0, 14.0, 3.8, rgb(0x8cb8bc));
            for (x, y, s) in [(9.0, 8.0, 3.0), (14.0, 7.4, 2.6), (20.0, 8.4, 3.0), (25.0, 8.0, 2.0)] {
                im.ell(x, y, s, s * 0.6, rgb(0xf8f8f0))
            }
            for x in [5, 26] {
                im.rect(x, 23, 3, 4, rgb(0xa88848));
                im.set(x, 23, rgb(0xe8c878))
            }
            // the towel
            im.rect(24, 10, 6, 9, rgb(0xf0e4d0));
            im.rect(24, 16, 6, 1, rgb(0xc07058))
        }
        "globe" => {
            im = Img::new(24, 38);
            let (w, b) = (ramp(0x8a5434), ramp(0xc89a48));
            // turned legs under a ring of wood, and a stretcher between them
            for (x, k) in [(3, 2), (18, 1)] {
                im.rect(x, 20, 3, 16, w[k]);
                im.rect(x, 20, 1, 16, w[k + 1]);
                for y in [24, 31] {
                    im.rect(x - 1, y, 5, 2, w[k + 1]);
                    im.rect(x - 1, y + 1, 5, 1, w[k.max(1) - 1])
                }
                im.rect(x, 36, 3, 1, b[2])
            }
            im.rect(6, 31, 12, 2, w[2]);
            im.rect(6, 31, 12, 1, w[3]);
            im.rect(11, 25, 2, 6, w[1]);
            im.ball(12.0, 30.5, 2.4, 2.0, 0x8a5434);
            // the world: seas, lands drawn by hand, and two lines round it
            const LAND: [&str; 17] = [
                "......ggg........",
                "...gg..gggg..g...",
                "..ggggg.gg..ggg..",
                ".gggggg..g.ggggg.",
                ".ggggg....gggggg.",
                "..gggg...ggggggs.",
                "...gg....ssgggss.",
                "...gs....sssgsss.",
                "....gg....ssss...",
                "....gggg..sgss...",
                "....ggggg..ggg...",
                "....ggggg..ggg...",
                ".....ggg....gg...",
                ".....gg..........",
                "......g.......g..",
                "..........ggg....",
                ".....wwwwwww.....",
            ];
            for (y, row) in LAND.iter().enumerate() {
                for (x, c) in row.bytes().enumerate() {
                    let (dx, dy) = (x as f32 - 8.0, y as f32 - 8.0);
                    let d = dx.hypot(dy);
                    if d > 8.3 {
                        continue;
                    }
                    let l = 1.2 - ((dx + 3.5).hypot(dy + 4.0) / 11.5) * 2.5;
                    let c = match c {
                        b'g' => 0x8ca064u32,
                        b's' => 0xc8b078,
                        b'w' => 0xe4e8e4,
                        _ => 0x5c98a8,
                    };
                    let line = y == 8 || (dx * 1.15 + dy * 0.35).round() as i32 == 0;
                    im.set(4 + x as i32, 4 + y as i32, tone(rgb(c), l + if line { 0.45 } else { 0.0 }))
                }
            }
            im.rect(8, 7, 2, 1, rgb(0xf4fafa));
            im.set(7, 8, rgb(0xf4fafa));
            // the brass arm it turns in, tilted
            for k in 0..60 {
                let a = -2.0 + k as f32 * 0.058;
                let (x, y) = (12.0 + a.cos() * 10.2, 12.0 + a.sin() * 10.2);
                im.set(
                    x as i32,
                    y as i32,
                    if a < -0.5 {
                        b[4]
                    } else if a < 0.7 {
                        b[3]
                    } else {
                        b[1]
                    },
                );
                im.set((x - a.cos()) as i32, (y - a.sin()) as i32, if a < 0.2 { b[2] } else { b[1] })
            }
            im.rect(7, 1, 3, 2, b[3]);
            im.rect(7, 1, 2, 1, b[4]);
            // and the horizon, which the legs hold up
            im.rect(1, 19, 22, 3, w[2]);
            im.rect(1, 19, 22, 1, w[4]);
            im.rect(1, 21, 22, 1, w[0]);
            for x in [4, 8, 12, 16, 20] {
                im.set(x, 20, b[3])
            }
        }
        "houseplan" => {
            // the rooms, drawn in ink on a sheet that has been rolled up too often
            im = Img::new(14, 24);
            im.rect(1, 5, 12, 13, rgb(0xe4ecec));
            im.rect(1, 17, 12, 1, rgb(0xb0bcbc));
            im.rect(1, 5, 12, 1, rgb(0xfafcfa));
            let i = rgb(0x5c8090);
            for (x, y, w, h) in [(3, 7, 8, 1), (3, 15, 8, 1), (3, 7, 1, 9), (10, 7, 1, 9), (7, 7, 1, 5), (7, 11, 2, 1)] {
                im.rect(x, y, w, h, i)
            }
            im.rect(5, 13, 1, 1, rgb(0xc85848));
            for x in [1, 12] {
                im.set(x, 5, rgb(0xc85848))
            }
        }
        "easel" => {
            im = Img::new(18, 38);
            for (a, b) in [(8, 1), (10, 16), (9, 9)] {
                im.thick(a as f32, 2.0, b as f32, 37.0, 1.0, ramp(OAK)[2])
            }
            im.rect(2, 7, 14, 18, rgb(0xf4ecd8));
            im.rect(2, 24, 14, 1, rgb(0xc8bca4));
            scene_in(&mut im, 3, 10, 12, 10, ask.var + 1);
            im.rect(1, 25, 16, 2, ramp(OAK)[3]);
            im.rect(1, 27, 16, 1, ramp(OAK)[1]);
            for (x, c) in [(4, 0xc85848u32), (7, 0x6c98a8), (12, 0xe0b850)] {
                im.rect(x, 24, 2, 1, rgb(c))
            }
        }
        "catbasket" => {
            // it was empty when you bought it
            im = Img::new(20, 20);
            weave(&mut im, 2, 9, 16, 8, 0xb88c58);
            im.ell(10.0, 10.0, 8.6, 4.0, tone(rgb(0xb88c58), 1.0));
            im.ell(10.0, 10.0, 7.0, 2.8, rgb(0xa85c4c));
            let up = (ask.f / 2) as f32 * 0.6;
            im.ell(10.0, 8.4 - up * 0.3, 5.6, 3.6 + up * 0.5, rgb(0xd89858));
            im.ell(8.6, 7.6, 3.4, 1.8, rgb(0xecb878));
            for x in [7, 10, 13] {
                im.rect(x, 6, 1, 3, rgb(0xb87838))
            }
            im.ell(5.4, 8.6, 2.6, 2.2, rgb(0xd89858));
            im.set(3, 6, rgb(0xd89858));
            im.set(7, 6, rgb(0xd89858));
            im.rect(4, 9, 2, 1, rgb(0x6a4028));
            im.line(14, 10, 8, 11, rgb(0xb87838))
        }
        "parlourscope" => {
            im = Img::new(32, 42);
            let (w, b) = (ramp(0x8a5434), ramp(0xc89a48));
            // the legs: oak, with brass feet and a chain between them
            for (x, k) in [(15.5f32, 1usize), (5.0, 2), (26.0, 1)] {
                for q in 0..21 {
                    let t = q as f32 / 20.0;
                    let (px, py) = ((15.0 + (x - 15.0) * t) as i32, 20 + q);
                    im.rect(px, py, 3, 1, w[k]);
                    im.rect(px, py, 1, 1, w[k + 1]);
                    im.rect(px + 2, py, 1, 1, w[k - 1]);
                    if q > 17 {
                        im.rect(px, py, 3, 1, b[if q == 18 { 4 } else { 2 }])
                    }
                }
            }
            for x in 10..23 {
                let sag = 32 + (2.2 - ((x - 16) as f32 / 4.4).powi(2)).max(0.0) as i32;
                im.set(x, sag, b[if x % 2 == 0 { 3 } else { 1 }])
            }
            // the head it swings on
            im.rect(13, 17, 7, 4, b[2]);
            im.rect(13, 17, 7, 1, b[4]);
            im.rect(13, 20, 7, 1, b[0]);
            im.rect(15, 14, 3, 3, b[1]);
            // the tube: laid out along its own length, so that the light runs straight down it
            let (ax, ay, dx, dy) = (4.0f32, 21.0f32, 0.83f32, -0.56f32);
            for y in 0..32 {
                for x in 0..32 {
                    let (px, py) = (x as f32 - ax, y as f32 - ay);
                    let (u, v) = (px * dx + py * dy, px * -dy + py * dx);
                    let (r, ring) = match u {
                        u if u < -0.6 => continue,
                        u if u < 1.6 => (1.6, true),
                        u if u < 6.0 => (1.9, false),
                        u if u < 7.6 => (3.0, true),
                        u if u < 15.0 => (2.6, false),
                        u if u < 16.6 => (3.5, true),
                        u if u < 26.0 => (3.3, false),
                        u if u < 29.4 => (4.3, true),
                        _ => continue,
                    };
                    if v.abs() > r {
                        continue;
                    }
                    let t = v / r;
                    let k = if t < -0.7 {
                        3
                    } else if t < -0.25 {
                        4
                    } else if t < 0.3 {
                        3
                    } else if t < 0.7 {
                        2
                    } else {
                        1
                    };
                    // leather on the long part, brass on the rest
                    let c = if ring || u < 15.0 { b[k] } else { ramp(0x4c6c5c)[k.min(3)] };
                    im.set(x, y, c);
                    if u > 28.4 {
                        im.set(x, y, rgb(if t < 0.0 { 0xd4ecf0 } else { 0x8cb4c0 }))
                    }
                }
            }
            // a little finder on top of it
            for q in 0..7 {
                let (x, y) = (9 + q, 10 - (q as f32 * 0.67) as i32);
                im.rect(x, y, 1, 2, b[3]);
                im.set(x, y, b[4])
            }
            im.set(11, 11, b[1]);
            im.set(14, 9, b[1]);
        }
        _ => return None,
    }
    Some(edged(im))
}

pub(super) fn draw(ask: &Ask) -> Option<Img> {
    let &Ask { kind, var, f, style, .. } = ask;
    if kind == "rug" {
        return Some(rug(style, (var / 100 % 100) as i32, (var % 100) as i32));
    }
    if let Some(im) = single(ask) {
        return Some(im);
    }
    // the cottage's own pictures and hangings
    if matches!(kind, "painting" | "tapestry") && style == "cottage" {
        let s = Set { make: Meadow, wood: OAK, edge: DARK, cloth: 0xb0604c, second: 0xe8d4a8, metal: 0xd8a860 };
        return s.hung(kind, var, f);
    }
    let s = set(style)?;
    Some(match kind {
        "kitchen" => s.kitchen(var),
        "bigbed" => s.bed(true, var),
        "bed" => s.bed(false, var),
        "table" => s.table((var / 100 % 100) as i32 * 16, (var % 100) as i32 * 16, var / 10000),
        "chair" => s.chair(var),
        "armchair" => s.armchair(var),
        "sofa" => s.sofa(),
        "bookcase" => s.bookcase(var),
        "wardrobe" => s.wardrobe(),
        "drawers" => s.drawers(var),
        "dresser" => s.dresser(),
        "desk" => s.desk(),
        "nightstand" => s.nightstand(),
        "sidetable" => s.small(var),
        "lamp" => s.lamp(),
        "plant" => s.plant(var),
        _ => return s.hung(kind, var, f),
    })
}
