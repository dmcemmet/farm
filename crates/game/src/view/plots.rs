//! How soil and plants answer to a hand, a tool or a passing leg.
use super::*;

/// Something that has just happened to a tile of soil.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Stir {
    /// The sod has just been turned.
    Tilled,
    /// Something went in.
    Sown,
    /// Water has just reached it.
    Wet,
    /// The crop has come off.
    Picked,
    /// Somebody brushed past, this way.
    Brushed(i8),
}
impl Stir {
    fn lasts(self) -> f32 {
        match self {
            Stir::Tilled => 0.16,
            Stir::Sown => 0.4,
            Stir::Wet => 0.5,
            Stir::Picked => 0.5,
            Stir::Brushed(_) => 0.7,
        }
    }
}

/// How a plant stands at the moment: pixels its top is pushed aside, and how tall it is drawn, 1 being itself.
pub(super) struct Stance {
    pub lean: i32,
    pub tall: f32,
}

impl View {
    pub(super) fn touch(&mut self, at: (i32, i32), s: Stir) {
        self.plots.retain(|p| p.0 != at || std::mem::discriminant(&p.1) != std::mem::discriminant(&s));
        self.plots.push((at, s, 0.0))
    }
    /// Ages what has happened to the soil, and sways the plants you walk through.
    pub(super) fn tick_plots(&mut self, dt: f32, w: &World) {
        for p in &mut self.plots {
            p.2 += dt
        }
        self.plots.retain(|p| p.2 < p.1.lasts());
        let here = (w.p.map, w.p.tile());
        if self.trod != here {
            self.trod = here;
            let crop = w.soil.get(&here.1).is_some_and(|s| s.crop.is_some());
            if here.0.tilled() && w.p.moving && crop && w.p.z <= 0.0 {
                self.touch(here.1, Stir::Brushed(if w.p.dir == Dir::Left { -1 } else { 1 }))
            }
        }
    }
    /// How far along the thing that happened to this tile is, in seconds.
    pub(super) fn since(&self, at: (i32, i32), s: Stir) -> Option<f32> {
        self.plots.iter().find(|p| p.0 == at && p.1 == s).map(|p| p.2)
    }
    /// Plants bend where they are pushed and spring back; they never slide.
    pub(super) fn stance(&self, at: (i32, i32)) -> Stance {
        let mut o = Stance { lean: 0, tall: 1.0 };
        for &(_, s, t) in self.plots.iter().filter(|p| p.0 == at) {
            let ring = |fast: f32, dies: f32| (-t * dies).exp() * (t * fast).cos();
            match s {
                Stir::Sown => o.tall *= 1.0 - ring(15.0, 7.0) * 0.8,
                // the weight of the water, and up again fresher
                Stir::Wet => o.tall *= 1.0 - (t * 11.0).sin() * (-t * 5.0).exp() * 0.22,
                Stir::Picked => {
                    o.tall *= 1.0 + ring(19.0, 6.0) * 0.2;
                    o.lean += (ring(27.0, 6.0) * 2.4).round() as i32
                }
                Stir::Brushed(way) => o.lean += ((t * 15.0).sin() * (-t * 4.5).exp() * 5.0 * way as f32).round() as i32,
                Stir::Tilled => {}
            }
        }
        o.tall = o.tall.clamp(0.2, 1.3);
        o
    }
}
