//! Updates. Only builds made by the release workflow have an address to ask; anything built from source never does.
//! Once a day the game reads a short list of the newest files. It fetches a newer program by itself, or when the player
//! says so, whichever is set. The new program has to match its checksum and start before it takes the old one's place, which is kept beside it.
//! `curl` does the talking: Windows, macOS and SteamOS all ship it, with the system's own certificates and proxy.
use game::{Ask, Update};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc::{channel, Receiver, Sender, TryRecvError};
use std::time::{Duration, Instant, SystemTime};

/// Such as `https://github.com/owner/repo/releases`.
const BASE: Option<&str> = option_env!("WICKMERE_UPDATES");
const HERE: &str = env!("CARGO_PKG_VERSION");
const DAY: u64 = 86400;
/// Seconds between tries when there was no answer.
const AGAIN: u64 = 3600;

/// The name of this system's program in a release.
fn asset() -> Option<&'static str> {
    if cfg!(all(target_os = "linux", target_arch = "x86_64")) {
        Some("wickmere-linux-x86_64")
    } else if cfg!(all(windows, target_arch = "x86_64")) {
        Some("wickmere-windows-x86_64.exe")
    } else if cfg!(target_os = "macos") {
        Some("wickmere-macos-universal")
    } else {
        None
    }
}

const NO_ANSWER: &str = "Can't reach the download page";
/// A program opened straight from the downloads folder on a Mac runs from a sealed copy.
const NO_ROOM: &str = if cfg!(target_os = "macos") {
    "Can't write here. Move the game to Applications, open it from there and try again"
} else {
    "Can't write to the game's folder"
};

type Version = (u32, u32, u32);
/// Exactly three plain numbers. Anything else is refused, since it goes into an address.
fn version(s: &str) -> Option<Version> {
    let v: Vec<u32> = s
        .split('.')
        .map(|p| if !p.is_empty() && p.len() < 7 && p.bytes().all(|b| b.is_ascii_digit()) { p.parse().ok() } else { None })
        .collect::<Option<_>>()?;
    if let [a, b, c] = v[..] {
        Some((a, b, c))
    } else {
        None
    }
}
fn newer(s: &str) -> bool {
    matches!((version(s), version(HERE)), (Some(a), Some(b)) if a > b)
}

#[derive(Debug, PartialEq)]
struct Offer {
    version: String,
    sha: String,
    size: u64,
    notes: Vec<String>,
}
/// `version 1.2.3`, then what's new as `note ...`, and a line per file: checksum, size, name.
fn manifest(t: &str, file: &str) -> Option<Offer> {
    let mut l = t.lines();
    let v = l.next()?.strip_prefix("version ")?.trim();
    version(v)?;
    l.find_map(|l| {
        let w: Vec<&str> = l.split_whitespace().collect();
        let [sha, size, name] = w[..] else { return None };
        (name == file && sha.len() == 64 && sha.bytes().all(|b| b.is_ascii_hexdigit()))
            .then(|| size.parse().ok())
            .flatten()
            .map(|size| Offer { version: v.into(), sha: sha.to_lowercase(), size, notes: notes(t) })
    })
}
/// A few short plain lines, whatever the list says.
fn notes(t: &str) -> Vec<String> {
    let v = t.lines().filter_map(|l| l.strip_prefix("note "));
    v.take(8).map(|l| l.chars().filter(|c| !c.is_control()).take(110).collect()).collect()
}

/// A program to run without a window of its own or any output.
pub fn quiet(program: &std::ffi::OsStr) -> Command {
    let mut c = Command::new(program);
    c.stdin(Stdio::null()).stderr(Stdio::null());
    // Steam points these at its own libraries, which other programs may not get on with
    c.env_remove("LD_LIBRARY_PATH").env_remove("LD_PRELOAD");
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x0800_0000);
    }
    c
}
fn curl(base: &str) -> Command {
    let mut c = quiet("curl".as_ref());
    c.args(["-fsSL", "--connect-timeout", "10", "--speed-limit", "100", "--speed-time", "30"]);
    if base.starts_with("https:") {
        c.args(["--proto", "=https", "--proto-redir", "=https"]);
    }
    c
}
fn ask(base: &str, file: &str) -> Option<Offer> {
    let o = curl(base)
        .args(["--max-time", "30", "--max-filesize", "65536"])
        .arg(format!("{base}/latest/download/manifest.txt"))
        .stdout(Stdio::piped())
        .output()
        .ok()?;
    if !o.status.success() {
        return None;
    }
    manifest(&String::from_utf8(o.stdout).ok()?, file)
}

fn beside(exe: &Path, end: &str) -> PathBuf {
    let mut n = exe.file_stem().unwrap_or_default().to_os_string();
    n.push(end);
    if let Some(x) = exe.extension() {
        n.push(".");
        n.push(x)
    }
    exe.with_file_name(n)
}
fn digest(p: &Path) -> std::io::Result<String> {
    Ok(Sha256::digest(std::fs::read(p)?).iter().map(|b| format!("{b:02x}")).collect())
}
/// Does the new program run here at all, and is it what it says it is?
fn starts(p: &Path, version: &str) -> bool {
    let Ok(mut c) = quiet(p.as_os_str()).arg("--version").stdout(Stdio::piped()).spawn() else { return false };
    let t = Instant::now();
    while matches!(c.try_wait(), Ok(None)) {
        if t.elapsed() > Duration::from_secs(20) {
            let _ = c.kill();
            let _ = c.wait();
            return false;
        }
        std::thread::sleep(Duration::from_millis(30));
    }
    c.wait_with_output()
        .is_ok_and(|o| o.status.success() && String::from_utf8_lossy(&o.stdout).trim() == format!("wickmere {version}"))
}

/// Fetch, check, and swap. On any trouble the program in use is left as it was.
fn install(base: &str, file: &str, o: &Offer, exe: &Path, tell: &dyn Fn(Update)) -> Result<(), &'static str> {
    let new = beside(exe, "-new");
    let r = fetch(base, file, o, &new, tell).and_then(|_| {
        let old = beside(exe, "-old");
        let _ = std::fs::remove_file(&old);
        std::fs::rename(exe, &old).map_err(|_| NO_ROOM)?;
        std::fs::rename(&new, exe).map_err(|_| {
            let _ = std::fs::rename(&old, exe);
            NO_ROOM
        })
    });
    if r.is_err() {
        let _ = std::fs::remove_file(&new);
    }
    r
}
/// Downloads a release to `new`, no bigger than it said it would be, and tells how far it has got.
fn fetch(base: &str, file: &str, o: &Offer, new: &Path, tell: &dyn Fn(Update)) -> Result<(), &'static str> {
    std::fs::write(new, b"").map_err(|_| NO_ROOM)?;
    tell(Update::Loading(0));
    let mut c = curl(base)
        .arg("--max-filesize")
        .arg(o.size.to_string())
        .arg("-o")
        .arg(new)
        .arg(format!("{base}/download/v{}/{file}", o.version))
        .stdout(Stdio::null())
        .spawn()
        .map_err(|_| "The download didn't work")?;
    let done = loop {
        match c.try_wait() {
            Ok(Some(s)) => break s.success(),
            Ok(None) => {}
            Err(_) => break false,
        }
        let n = std::fs::metadata(new).map_or(0, |m| m.len());
        tell(Update::Loading((n * 100 / o.size.max(1)).min(99) as u8));
        std::thread::sleep(Duration::from_millis(200));
    };
    if !done {
        return Err("The download didn't work");
    }
    if digest(new).ok().as_deref() != Some(&o.sha) {
        return Err("The download was damaged");
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(new, std::fs::Permissions::from_mode(0o755)).map_err(|_| NO_ROOM)?;
    }
    if !starts(new, &o.version) {
        return Err("The new version won't run here");
    }
    Ok(())
}

enum News {
    State(Update),
    Notes(Vec<String>),
}
/// Looks for newer versions and installs them. It works on a thread, and the game sees only `game::Updates`.
pub struct Updater {
    on: Option<(String, &'static str, PathBuf)>,
    note: PathBuf,
    rx: Option<Receiver<News>>,
    /// Told what the last answer was, on starting.
    told: bool,
    /// When it is time to ask again.
    next: u64,
    /// A version that wouldn't install by itself. It isn't tried again until the player asks.
    stuck: String,
}
impl Updater {
    pub fn new(dir: &Path) -> Updater {
        let on =
            BASE.filter(|b| !b.is_empty()).zip(asset()).and_then(|(b, a)| Some((b.into(), a, std::env::current_exe().ok()?)));
        Updater { on, note: dir.join("updates.txt"), rx: None, told: false, next: 0, stuck: String::new() }
    }
    pub fn none() -> Updater {
        Updater { on: None, note: PathBuf::new(), rx: None, told: true, next: 0, stuck: String::new() }
    }
    fn go(&mut self, f: impl FnOnce(&dyn Fn(News)) + Send + 'static) {
        let (tx, rx): (Sender<News>, _) = channel();
        self.rx = Some(rx);
        std::thread::spawn(move || {
            f(&|n| {
                let _ = tx.send(n);
            })
        });
    }
    /// Called with every update of the game.
    pub fn tick(&mut self, g: &mut game::Game) {
        let Some((base, file, exe)) = self.on.clone() else { return };
        g.updates.able = true;
        if let Some(rx) = &self.rx {
            loop {
                match rx.try_recv() {
                    Ok(News::State(u)) => g.update_news(u),
                    Ok(News::Notes(n)) => g.updates.notes = n,
                    Err(TryRecvError::Empty) => break,
                    Err(TryRecvError::Disconnected) => {
                        self.rx = None;
                        break;
                    }
                }
            }
        }
        let now = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map_or(0, |d| d.as_secs());
        if !self.told {
            self.told = true;
            // when we last asked, what the answer was, and what was new in it
            let t = std::fs::read_to_string(&self.note).unwrap_or_default();
            let (when, seen) = t.lines().next().and_then(|l| l.trim().split_once(' ')).unwrap_or(("0", ""));
            let when = when.parse().unwrap_or(0);
            // a clock that has been put back mustn't stop us asking
            self.next = if when > now { 0 } else { when + DAY };
            if g.settings.updates && newer(seen) {
                g.updates.notes = notes(&t);
                g.update_news(Update::Offered(seen.into()))
            }
        }
        // one thing at a time, and nothing more once the new version is in place
        if self.rx.is_some() || matches!(g.updates.state, Update::Ready(_)) {
            g.updates.ask = None;
            return;
        }
        let asked = g.updates.ask.take();
        if asked == Some(Ask::Check) || asked.is_none() && g.settings.updates && now >= self.next {
            self.next = now + AGAIN;
            let (note, aloud) = (self.note.clone(), asked.is_some());
            if aloud {
                g.update_news(Update::Checking)
            }
            return self.go(move |tell| match ask(&base, file) {
                Some(o) => {
                    if let Some(d) = note.parent() {
                        let _ = std::fs::create_dir_all(d);
                    }
                    let lines: String = o.notes.iter().map(|n| format!("note {n}\n")).collect();
                    let _ = std::fs::write(&note, format!("{now} {}\n{lines}", o.version));
                    let new = newer(&o.version);
                    tell(News::Notes(o.notes));
                    if new {
                        tell(News::State(Update::Offered(o.version)))
                    } else {
                        tell(News::State(if aloud { Update::Latest } else { Update::None }))
                    }
                }
                None if aloud => tell(News::State(Update::Failed(NO_ANSWER.into()))),
                None => {}
            });
        }
        let by_itself = match &g.updates.state {
            Update::Offered(v) if g.settings.updates && g.settings.fetch && *v != self.stuck => Some(v.clone()),
            _ => None,
        };
        if asked == Some(Ask::Fetch) || by_itself.is_some() {
            let quietly = asked.is_none();
            if let Some(v) = by_itself {
                self.stuck = v
            }
            g.update_news(Update::Loading(0));
            self.go(move |tell| {
                let fail = |v: Option<String>, why: &str| {
                    // nobody asked, so nobody needs to hear; the offer stands
                    tell(News::State(match v {
                        Some(v) if quietly => Update::Offered(v),
                        _ if quietly => Update::None,
                        _ => Update::Failed(why.into()),
                    }))
                };
                match ask(&base, file) {
                    Some(o) if newer(&o.version) => {
                        tell(News::Notes(o.notes.clone()));
                        match install(&base, file, &o, &exe, &|u| tell(News::State(u))) {
                            Ok(()) => tell(News::State(Update::Ready(o.version))),
                            Err(e) => fail(Some(o.version), e),
                        }
                    }
                    Some(_) => tell(News::State(Update::Latest)),
                    None => fail(None, NO_ANSWER),
                }
            });
        }
    }
    /// Start the program that now stands where this one did.
    pub fn restart(&self) {
        let Some((_, _, exe)) = &self.on else { return };
        let mut c = Command::new(exe);
        c.args(std::env::args_os().skip(1));
        // taking over this process keeps Steam's idea of what is running intact
        #[cfg(unix)]
        {
            use std::os::unix::process::CommandExt;
            eprintln!("Couldn't restart: {}", c.exec());
        }
        #[cfg(not(unix))]
        if let Err(e) = c.spawn() {
            eprintln!("Couldn't restart: {e}")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn versions_and_manifests() {
        assert!(newer("999.0.0") && !newer(HERE) && !newer("0.0.1"));
        for bad in ["", "1.2", "1.2.3.4", "1.2.x", "../1.2", "1.2.3-rc1", "1..3", "+1.2.3"] {
            assert_eq!(version(bad), None, "{bad}")
        }
        assert!(version("0.10.0") > version("0.9.9"));
        let sha = "ab".repeat(32);
        let t = format!("version 1.2.3\nnote Better hats\n{sha} 10 other\n{sha} 42 mine\n");
        assert_eq!(
            manifest(&t, "mine"),
            Some(Offer { version: "1.2.3".into(), sha: sha.clone(), size: 42, notes: vec!["Better hats".into()] })
        );
        for (t, f) in
            [(t.as_str(), "missing"), ("<html>", "mine"), ("version ../..\n", "mine"), ("version 1.2.3\nabc 42 mine\n", "mine")]
        {
            assert_eq!(manifest(t, f), None)
        }
    }
    /// The whole exchange against a folder laid out like a release.
    #[cfg(target_os = "linux")]
    #[test]
    fn swaps_only_for_a_good_download() {
        let d = std::env::temp_dir().join(format!("wickmere-update-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        for p in ["latest/download", "download/v9.9.9", "home"] {
            std::fs::create_dir_all(d.join(p)).unwrap()
        }
        let base = format!("file://{}", d.display());
        let exe = d.join("home/wickmere");
        let put = |body: &str, sha: Option<String>| {
            let f = d.join("download/v9.9.9/game");
            std::fs::write(&f, body).unwrap();
            let sha = sha.unwrap_or_else(|| digest(&f).unwrap());
            std::fs::write(d.join("latest/download/manifest.txt"), format!("version 9.9.9\n{sha} {} game\n", body.len()))
                .unwrap();
            std::fs::write(&exe, "the old one").unwrap();
            install(&base, "game", &ask(&base, "game").unwrap(), &exe, &|_| {})
        };
        let same = || std::fs::read_to_string(&exe).unwrap() == "the old one" && !d.join("home/wickmere-new").exists();
        assert!(put("#!/bin/sh\necho wickmere 9.9.9\n", Some("0".repeat(64))).is_err() && same(), "wrong checksum");
        assert!(put("#!/bin/sh\necho wickmere 9.9.8\n", None).is_err() && same(), "wrong version inside");
        assert!(put("#!/bin/sh\nexit 1\n", None).is_err() && same(), "doesn't start");
        assert_eq!(put("#!/bin/sh\necho wickmere 9.9.9\n", None), Ok(()));
        assert!(std::fs::read_to_string(&exe).unwrap().contains("9.9.9"));
        assert_eq!(std::fs::read_to_string(d.join("home/wickmere-old")).unwrap(), "the old one");
        std::fs::remove_dir_all(&d).unwrap();
    }
}
