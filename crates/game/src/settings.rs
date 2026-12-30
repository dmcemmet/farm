//! Player preferences and where data is kept.
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// 0..=10
    pub music: u8,
    pub sound: u8,
    /// Added to the automatic integer scale.
    pub zoom: i8,
    /// 0 automatic, 1 full speed, 2 balanced (40/30), 3 saver (30)
    pub power: u8,
    pub fullscreen: bool,
    pub click_walk: bool,
    pub shake: bool,
    pub rumble: bool,
    pub text: u8,
    pub prompts: u8,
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
            lang: 0,
            she: false,
        }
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
