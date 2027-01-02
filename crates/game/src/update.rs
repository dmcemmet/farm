//! What the player sees of updates. The window does the asking and fetching.

/// Where a newer version of the game has got to.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Update {
    #[default]
    None,
    Checking,
    /// Asked, and there is nothing newer.
    Latest,
    Offered(String),
    Loading(u8),
    /// In place. It runs from the next start.
    Ready(String),
    Failed(String),
}
/// What the player wants done about a newer version.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ask {
    Check,
    Fetch,
}
/// What the game knows of newer versions. The shell does the work: see `update.rs` in `app`.
#[derive(Default)]
pub struct Updates {
    pub state: Update,
    /// What the newer version brings.
    pub notes: Vec<String>,
    /// What the player asked for.
    pub ask: Option<Ask>,
    /// This copy came from a release, so it knows where to look.
    pub able: bool,
    /// The first start since this version arrived.
    pub fresh: bool,
}

/// This version.
pub const HERE: &str = env!("CARGO_PKG_VERSION");

/// The lines about a version in CHANGELOG.md.
pub fn changes(version: &str) -> Vec<&'static str> {
    include_str!("../../../CHANGELOG.md")
        .lines()
        .skip_while(|l| l.strip_prefix("## ") != Some(version))
        .skip(1)
        .take_while(|l| !l.starts_with("## "))
        .filter_map(|l| l.strip_prefix("- "))
        .collect()
}

impl crate::Game {
    /// The window tells of news here.
    pub fn update_news(&mut self, u: Update) {
        if self.updates.state == u {
            return;
        }
        if let (Update::Ready(v), crate::Screen::Play) = (&u, &self.screen) {
            self.toast(format!("Version {v} is ready. It starts the next time you play."))
        }
        self.updates.state = u
    }
    /// Notice when this is the first start of a new version.
    pub fn note_version(&mut self) {
        if self.settings.version != HERE {
            self.updates.fresh = !self.settings.version.is_empty();
            self.settings.version = HERE.into();
            self.save_settings()
        }
    }
}

#[cfg(test)]
#[test]
fn this_version_says_what_is_new() {
    let v = changes(HERE);
    assert!(!v.is_empty(), "CHANGELOG.md has nothing about {HERE}");
    for l in v {
        assert!(l.len() <= 110 && l.chars().all(|c| c == ' ' || art::font::GLYPHS.contains_key(&c)), "{l}")
    }
}
