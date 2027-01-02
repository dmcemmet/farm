//! Player preferences and where data is kept.
use crate::{input::Device, layout::Layout};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// What the player has chosen. Kept beside the saves, and the same for all of them.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// 0..=10
    pub music: u8,
    pub sound: u8,
    /// Added to the automatic integer scale.
    pub zoom: i8,
    /// The same for the interface.
    pub ui: i8,
    /// 0 automatic, 1 full speed, 2 balanced (40/30), 3 saver (30)
    pub power: u8,
    pub fullscreen: bool,
    pub click_walk: bool,
    pub shake: bool,
    pub rumble: bool,
    pub text: u8,
    pub prompts: u8,
    /// Which of `Layout::ALL` a controller follows.
    pub layout: u8,
    /// Look for a newer version once a day.
    pub updates: bool,
    /// Fetch it too, without asking.
    pub fetch: bool,
    /// The version that last ran here.
    pub version: String,
    /// 0 whatever the computer speaks, 1 English, 2 Polish
    pub lang: u8,
    /// Spoken to as a woman, in languages where that changes the words.
    pub she: bool,
}
impl Default for Settings {
    fn default() -> Self {
        Settings {
            music: 6,
            sound: 8,
            zoom: 0,
            ui: 0,
            power: 0,
            fullscreen: false,
            click_walk: cfg!(target_os = "macos"),
            shake: true,
            rumble: true,
            updates: true,
            fetch: true,
            version: String::new(),
            text: 1,
            prompts: 0,
            layout: 0,
            lang: 0,
            she: false,
        }
    }
}

/// Screen pixels per game pixel when nobody has asked for anything else: about 270 lines up to 1440p. A taller screen
/// is no bigger on the desk, only finer, so there it's 360.
fn auto(h: i32) -> i32 {
    let fit = |lines: f32| (h as f32 / lines).round() as i32;
    if h > 1440 {
        fit(360.0).max(5)
    } else {
        fit(270.0).max(1)
    }
}
/// How far either way the automatic size can be taken: never fewer than 400x225, and never more lines than `most`.
fn span((w, h): (i32, i32), most: i32) -> (i8, i8) {
    let big = (w / 400).min(h / 225).max(1);
    let small = ((h + most - 1) / most).clamp(1, big);
    ((small - auto(h)) as i8, (big - auto(h)) as i8)
}
pub fn zooms(screen: (i32, i32)) -> (i8, i8) {
    span(screen, 540)
}
pub fn sizes(screen: (i32, i32)) -> (i8, i8) {
    span(screen, 720)
}
impl Settings {
    /// What the player says they hold, or else what they seem to.
    pub fn device(&self, seen: Device) -> Device {
        match self.prompts {
            1 => Device::Keys,
            2 => Device::Xbox,
            3 => Device::PlayStation,
            4 => Device::Deck,
            5 => Device::Nintendo,
            _ => seen,
        }
    }
    /// The same for a controller that has just been used, whose buttons must do what the prompts say.
    pub fn pad(&self, seen: Device) -> Device {
        Some(self.device(seen)).filter(|d| d.pad()).unwrap_or(seen)
    }
    pub fn layout(&self) -> Layout {
        Layout::of(self.layout)
    }
    /// Screen pixels per pixel of the world, and of the interface.
    pub fn scales(&self, screen: (i32, i32)) -> (i32, i32) {
        let at = |d: i8, (lo, hi): (i8, i8)| auto(screen.1) + d.clamp(lo, hi) as i32;
        (at(self.zoom, zooms(screen)), at(self.ui, sizes(screen)))
    }
}

/// Named text blobs: saves and settings.
pub trait Store {
    fn read(&self, name: &str) -> Option<String>;
    /// The version before the last write, if kept.
    fn backup(&self, _name: &str) -> Option<String> {
        None
    }
    fn write(&mut self, name: &str, text: &str) -> Result<(), String>;
    /// Put a second copy by, for `backup`.
    fn spare(&mut self, _name: &str, _text: &str) {}
    fn remove(&mut self, name: &str);
}
/// Saves that are only kept in memory, for tests.
#[derive(Default)]
pub struct MemStore(pub HashMap<String, String>);
impl Store for MemStore {
    fn read(&self, n: &str) -> Option<String> {
        self.0.get(n).cloned()
    }
    fn write(&mut self, n: &str, t: &str) -> Result<(), String> {
        self.0.insert(n.into(), t.into());
        Ok(())
    }
    fn remove(&mut self, n: &str) {
        self.0.remove(n);
    }
}
/// Files in a directory. Writes go to a temporary file first so a crash can't eat a save,
/// and a copy from the start of the day is kept beside it.
pub struct DirStore(pub std::path::PathBuf);
impl Store for DirStore {
    fn read(&self, n: &str) -> Option<String> {
        let p = self.0.join(format!("{n}.ron"));
        std::fs::read_to_string(&p).ok().or_else(|| std::fs::read_to_string(p.with_extension("bak")).ok())
    }
    fn backup(&self, n: &str) -> Option<String> {
        std::fs::read_to_string(self.0.join(format!("{n}.bak"))).ok()
    }
    fn write(&mut self, n: &str, t: &str) -> Result<(), String> {
        let e = |e: std::io::Error| e.to_string();
        std::fs::create_dir_all(&self.0).map_err(e)?;
        let p = self.0.join(format!("{n}.ron"));
        let tmp = p.with_extension("tmp");
        std::fs::write(&tmp, t).map_err(e)?;
        std::fs::rename(&tmp, &p).map_err(e)
    }
    fn spare(&mut self, n: &str, t: &str) {
        let tmp = self.0.join(format!("{n}.bak.tmp"));
        if std::fs::write(&tmp, t).is_ok() {
            let _ = std::fs::rename(&tmp, self.0.join(format!("{n}.bak")));
        }
    }
    fn remove(&mut self, n: &str) {
        let p = self.0.join(format!("{n}.ron"));
        let _ = std::fs::remove_file(p.with_extension("bak"));
        let _ = std::fs::remove_file(p);
    }
}
