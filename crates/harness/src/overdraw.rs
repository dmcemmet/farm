//! How many times each pixel is painted before a picture is done. Counted exactly, by going over the same quads the
//! graphics card is given, so it doesn't depend on which card that is.
use crate::*;
use art::canvas::rgb;
use art::draw::*;

/// One layer: the world at its own size, or the interface at the size of the screen.
#[derive(Default, Clone)]
pub struct Layer {
    pub w: i32,
    pub h: i32,
    /// Times the card works out a colour for each pixel, and times that colour is actually put down.
    pub run: Vec<u16>,
    pub laid: Vec<u16>,
    /// Pixels painted that something solid then covered.
    pub hidden: u64,
    /// The widest quads: how many pixels were worked out, how many of those were empty, and which quad.
    pub worst: Vec<(u32, u32, usize)>,
}
impl Layer {
    fn new(w: i32, h: i32) -> Layer {
        let n = (w * h) as usize;
        Layer { w, h, run: vec![0; n], laid: vec![0; n], ..Default::default() }
    }
    /// Counts how often each pixel is drawn on, in the way the graphics card would.
    fn count(&mut self, quads: &[Quad], k: i32, pages: &[&Img; 2]) {
        // what has been put down on each pixel since something solid was
        let mut over = vec![0u16; self.run.len()];
        for (i, q) in quads.iter().enumerate() {
            let (x0, y0, w, h) = (q.x as i32 * k, q.y as i32 * k, q.w as i32 * k, q.h as i32 * k);
            let lean = (q.flags as i32 >> 16) * k;
            let page = pages[(q.flags & 1) as usize];
            let (mut run, mut none) = (0, 0);
            for y in y0.max(0)..(y0 + h).min(self.h) {
                for x in (x0 + lean.min(0)).max(0)..(x0 + w + lean.max(0)).min(self.w) {
                    let (mut px, py) = (x - x0, y - y0);
                    if lean != 0 {
                        // the shape itself leans, so only what is within it is worked out
                        px -= lean * (h - 1 - py) / h;
                        if px < 0 || px >= w {
                            continue;
                        }
                    }
                    let n = (y * self.w + x) as usize;
                    self.run[n] += 1;
                    run += 1;
                    let mut sx = px * q.sw as i32 / w;
                    if q.flags & 2 != 0 {
                        sx = q.sw as i32 - 1 - sx
                    }
                    let a = (page.get(q.sx as i32 + sx, q.sy as i32 + py * q.sh as i32 / h) >> 24) * (q.tint >> 24) / 255;
                    if a == 0 {
                        none += 1;
                        continue;
                    }
                    self.laid[n] += 1;
                    if a == 255 {
                        self.hidden += over[n] as u64;
                        over[n] = 0
                    }
                    over[n] += 1
                }
            }
            self.worst.push((run, none, i))
        }
        self.worst.sort_by_key(|w| std::cmp::Reverse(w.0));
        self.worst.truncate(6)
    }
    pub fn mean(&self, v: &[u16]) -> f32 {
        v.iter().map(|n| *n as u64).sum::<u64>() as f32 / v.len() as f32
    }
    pub fn most(&self) -> u16 {
        self.run.iter().copied().max().unwrap_or(0)
    }
    /// Blue is once, green a few times, then yellow, and red for ten and more.
    pub fn map(&self) -> Img {
        let cols =
            [0x101018u32, 0x203860, 0x285c78, 0x2c7c6c, 0x4c9850, 0x98ac40, 0xd8b038, 0xe08830, 0xd85c30, 0xc83430, 0xffd0d0];
        let mut o = Img::new(self.w, self.h);
        for (p, n) in o.px.iter_mut().zip(&self.run) {
            *p = rgb(cols[(*n as usize).min(10)])
        }
        o
    }
}

/// How much is drawn on top of what, for each layer of a frame.
pub struct Paint {
    pub world: Layer,
    pub ui: Layer,
    pub lamps: Layer,
    pub scale: i32,
}
impl Paint {
    /// Colours worked out for each pixel of the screen, all passes together.
    pub fn each(&self) -> f32 {
        let k = (self.scale * self.scale) as f32;
        (self.world.mean(&self.world.run) + self.lamps.mean(&self.lamps.run)) / k + 1.0 + self.ui.mean(&self.ui.run)
    }
}
/// Counts it for the frame this rig is showing.
pub fn of(r: &Rig) -> Paint {
    let f = &r.g.frame;
    let k = f.scale.max(1);
    let pages = [&r.g.atlas.img, &r.g.view.ground];
    let mut world = Layer::new(f.w, f.h);
    world.count(&f.world, 1, &pages);
    let mut ui = Layer::new(f.w * k, f.h * k);
    ui.count(&f.ui, f.ui_scale.max(1), &pages);
    let mut lamps = Layer::new(f.w, f.h);
    for l in &f.lights {
        let r = l.r as i32;
        for y in (l.y as i32 - r).max(0)..(l.y as i32 + r).min(f.h) {
            for x in (l.x as i32 - r).max(0)..(l.x as i32 + r).min(f.w) {
                lamps.run[(y * f.w + x) as usize] += 1
            }
        }
    }
    Paint { world, ui, lamps, scale: k }
}
