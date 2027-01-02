//! Getting a frame onto the window: the graphics card if there is one, plain memory if not.
use art::{canvas::Img, draw::*};
use gpu::Gpu;
use std::num::NonZeroU32;
use std::sync::Arc;
use wgpu::CurrentSurfaceTexture as Got;
use winit::window::Window;

/// What became of a picture.
pub enum Shown {
    Yes,
    /// The window has just changed. Try again.
    Later,
    /// The graphics card has gone away, and a new `Screen` is needed.
    Lost,
}
/// Where pictures go: to the graphics card, or straight into the window's memory if there is no card that works.
pub enum Screen {
    Card { gpu: Box<Gpu>, surface: wgpu::Surface<'static>, conf: wgpu::SurfaceConfiguration },
    Plain { surface: softbuffer::Surface<Arc<Window>, Arc<Window>>, size: (u32, u32) },
}

impl Screen {
    /// Tries the graphics card first, unless `cpu` says not to.
    pub fn new(w: Arc<Window>, cpu: bool) -> Result<Screen, String> {
        if !cpu {
            match Self::card(w.clone()) {
                Ok(s) => return Ok(s),
                Err(e) => eprintln!("No usable graphics card ({e}); drawing on the processor."),
            }
        }
        let c = softbuffer::Context::new(w.clone()).map_err(|e| e.to_string())?;
        let s = w.inner_size();
        Ok(Screen::Plain {
            surface: softbuffer::Surface::new(&c, w).map_err(|e| e.to_string())?,
            size: (s.width.max(1), s.height.max(1)),
        })
    }
    fn card(w: Arc<Window>) -> Result<Screen, String> {
        let inst = gpu::instance();
        let s = w.inner_size();
        let surface = inst.create_surface(w).map_err(|e| e.to_string())?;
        let gpu = Gpu::new(&inst, Some(&surface), false)?;
        let conf = gpu.surface_config(s.width, s.height);
        surface.configure(&gpu.device, &conf);
        Ok(Screen::Card { gpu: Box::new(gpu), surface, conf })
    }
    pub fn name(&self) -> String {
        match self {
            Screen::Card { gpu, .. } => format!("{} ({:?})", gpu.info.name, gpu.info.backend),
            Screen::Plain { .. } => "processor".into(),
        }
    }
    pub fn resize(&mut self, w: u32, h: u32) {
        match self {
            Screen::Card { gpu, surface, conf } => {
                *conf = gpu.surface_config(w, h);
                surface.configure(&gpu.device, conf)
            }
            Screen::Plain { size, .. } => *size = (w, h),
        }
    }
    /// Draws a frame and puts it on the window.
    pub fn show(&mut self, f: &Frame, atlas: &mut Atlas, ground: &Img, ground_id: u64) -> Shown {
        match self {
            Screen::Card { gpu, surface, conf } => {
                let (t, stale) = match surface.get_current_texture() {
                    Got::Success(t) => (t, false),
                    Got::Suboptimal(t) => (t, true),
                    Got::Outdated => {
                        surface.configure(&gpu.device, conf);
                        return Shown::Later;
                    }
                    Got::Lost => return Shown::Lost,
                    _ => return Shown::Later,
                };
                gpu.upload(atlas, ground, ground_id);
                gpu.draw(f, &t.texture.create_view(&Default::default()), conf.width, conf.height);
                t.present();
                if stale {
                    surface.configure(&gpu.device, conf);
                }
                Shown::Yes
            }
            Screen::Plain { surface, size } => {
                atlas.dirty.clear();
                let p = raster_at(f, &atlas.img, ground, f.scale);
                let (Some(w), Some(h)) = (NonZeroU32::new(size.0), NonZeroU32::new(size.1)) else { return Shown::Later };
                if surface.resize(w, h).is_err() {
                    return Shown::Later;
                }
                let Ok(mut b) = surface.buffer_mut() else { return Shown::Later };
                for (y, r) in b.chunks_mut(size.0 as usize).enumerate().take(p.h as usize) {
                    let n = r.len().min(p.w as usize);
                    r[..n].copy_from_slice(&p.px[y * p.w as usize..][..n])
                }
                match b.present() {
                    Ok(_) => Shown::Yes,
                    Err(_) => Shown::Later,
                }
            }
        }
    }
}
