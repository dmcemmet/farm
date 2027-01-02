//! Sound out. The stream is paused whenever there is nothing to hear, which lets the audio
//! hardware and the callback thread sleep.
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use game::audio::Mixer;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;

enum Say {
    Play(&'static str),
    Track(&'static str),
    Level(f32, f32),
}
/// The way to the sound card. Without one everything still works, in silence.
pub struct Speaker {
    stream: Option<cpal::Stream>,
    to: Sender<Say>,
    track: &'static str,
    level: (u8, u8),
    quiet: Arc<AtomicBool>,
    on: bool,
    listen: bool,
}

impl Speaker {
    pub fn new() -> Speaker {
        let (to, from) = channel();
        let quiet = Arc::new(AtomicBool::new(false));
        let stream = open(from, quiet.clone()).map_err(|e| eprintln!("No sound: {e}")).ok();
        Speaker { stream, to, track: "", level: (255, 255), quiet, on: false, listen: true }
    }
    pub fn play(&mut self, s: &'static str) {
        if self.listen && self.level.1 > 0 {
            self.wake();
            let _ = self.to.send(Say::Play(s));
        }
    }
    /// Which music, how loud, and whether anybody is listening. Cheap to call every frame: only changes are sent.
    pub fn set(&mut self, track: &'static str, music: u8, sound: u8, listen: bool) {
        self.listen = listen;
        if self.stream.is_none() {
            return;
        }
        if track != self.track {
            self.track = track;
            let _ = self.to.send(Say::Track(track));
        }
        if (music, sound) != self.level {
            self.level = (music, sound);
            let c = |v: u8| (v as f32 / 10.0).powf(1.6);
            let _ = self.to.send(Say::Level(c(music) * 0.8, c(sound)));
            if listen {
                self.wake()
            }
        }
        if !listen || self.quiet.load(Relaxed) {
            if self.on {
                self.on = false;
                let _ = self.stream.as_ref().unwrap().pause();
            }
        } else if music > 0 {
            self.wake()
        }
    }
    fn wake(&mut self) {
        if !self.on {
            if let Some(s) = &self.stream {
                self.quiet.store(false, Relaxed);
                self.on = s.play().is_ok()
            }
        }
    }
}

fn open(from: Receiver<Say>, quiet: Arc<AtomicBool>) -> Result<cpal::Stream, String> {
    let d = cpal::default_host().default_output_device().ok_or("no output device")?;
    let c = d.default_output_config().map_err(|e| e.to_string())?;
    match c.sample_format() {
        cpal::SampleFormat::F32 => run::<f32>(&d, c.into(), from, quiet),
        cpal::SampleFormat::I16 => run::<i16>(&d, c.into(), from, quiet),
        cpal::SampleFormat::U16 => run::<u16>(&d, c.into(), from, quiet),
        cpal::SampleFormat::I32 => run::<i32>(&d, c.into(), from, quiet),
        f => Err(format!("unsupported format {f}")),
    }
}
/// Opens a stream in the sound card's own format, with a `Mixer` that only the sound thread touches.
fn run<T: cpal::SizedSample + cpal::FromSample<f32>>(
    d: &cpal::Device,
    c: cpal::StreamConfig,
    from: Receiver<Say>,
    quiet: Arc<AtomicBool>,
) -> Result<cpal::Stream, String> {
    let mut m = Mixer::new(c.sample_rate);
    let ch = c.channels as usize;
    let mut buf: Vec<f32> = Vec::new();
    d.build_output_stream(
        c,
        move |out: &mut [T], _: &cpal::OutputCallbackInfo| {
            for s in from.try_iter() {
                match s {
                    Say::Play(n) => m.play(n),
                    Say::Track(t) => m.track(t),
                    Say::Level(a, b) => {
                        m.music = a;
                        m.sound = b
                    }
                }
            }
            buf.resize(out.len(), 0.0);
            m.fill(&mut buf, ch);
            for (o, v) in out.iter_mut().zip(&buf) {
                *o = T::from_sample(*v)
            }
            if m.silent() {
                quiet.store(true, Relaxed)
            }
        },
        |e| eprintln!("Sound: {e}"),
        None,
    )
    .map_err(|e| e.to_string())
}
