//! Updates. Only builds made by the release workflow have an address to ask; anything built from source never does.
//! Once a day the game reads a short list of the newest files. Nothing is fetched until the player says so, and the
//! new program has to match its checksum and start before it takes the old one's place, which is kept beside it.
//! `curl` does the talking: Windows, macOS and SteamOS all ship it, with the system's own certificates and proxy.
use game::Update;
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::time::{Duration, Instant, SystemTime};

/// Such as `https://github.com/owner/repo/releases`.
const BASE: Option<&str> = option_env!("WICKMERE_UPDATES");
const HERE: &str = env!("CARGO_PKG_VERSION");
const DAY: u64 = 86400;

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
}
/// `version 1.2.3`, then a line per file: checksum, size, name.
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
            .map(|size| Offer { version: v.into(), sha: sha.to_lowercase(), size })
    })
}

fn quiet(program: &std::ffi::OsStr) -> Command {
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
        std::fs::rename(exe, &old).map_err(|_| "Can't write to the game's folder")?;
        std::fs::rename(&new, exe).map_err(|_| {
            let _ = std::fs::rename(&old, exe);
            "Can't write to the game's folder"
        })
    });
    if r.is_err() {
        let _ = std::fs::remove_file(&new);
    }
    r
}
fn fetch(base: &str, file: &str, o: &Offer, new: &Path, tell: &dyn Fn(Update)) -> Result<(), &'static str> {
    std::fs::write(new, b"").map_err(|_| "Can't write to the game's folder")?;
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
        std::fs::set_permissions(new, std::fs::Permissions::from_mode(0o755)).map_err(|_| "Can't write to the game's folder")?;
    }
    if !starts(new, &o.version) {
        return Err("The new version won't run here");
    }
    Ok(())
}

pub struct Updater {
    on: Option<(&'static str, &'static str, PathBuf)>,
    note: PathBuf,
    rx: Option<Receiver<Update>>,
    checked: bool,
}
impl Updater {
    pub fn new(dir: &Path) -> Updater {
        let on = BASE.filter(|b| !b.is_empty()).zip(asset()).and_then(|(b, a)| Some((b, a, std::env::current_exe().ok()?)));
        Updater { on, note: dir.join("updates.txt"), rx: None, checked: false }
    }
    pub fn none() -> Updater {
        Updater { on: None, note: PathBuf::new(), rx: None, checked: true }
    }
    fn go(&mut self, f: impl FnOnce(Sender<Update>) + Send + 'static) {
        let (tx, rx) = channel();
        self.rx = Some(rx);
        std::thread::spawn(move || f(tx));
    }
    /// Called with every update of the game.
    pub fn tick(&mut self, g: &mut game::Game) {
        let Some((base, file, exe)) = self.on.clone() else { return };
        if let Some(rx) = &self.rx {
            while let Ok(u) = rx.try_recv() {
                g.update_state = u
            }
        }
        if !self.checked && g.settings.updates {
            self.checked = true;
            // when we last asked, and what the answer was
            let t = std::fs::read_to_string(&self.note).unwrap_or_default();
            let (when, seen) = t.trim().split_once(' ').unwrap_or(("0", ""));
            let now = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map_or(0, |d| d.as_secs());
            if newer(seen) {
                g.update_state = Update::Offered(seen.into())
            }
            if now.abs_diff(when.parse().unwrap_or(0)) > DAY {
                let note = self.note.clone();
                self.go(move |tx| {
                    if let Some(o) = ask(base, file) {
                        if let Some(d) = note.parent() {
                            let _ = std::fs::create_dir_all(d);
                        }
                        let _ = std::fs::write(&note, format!("{now} {}\n", o.version));
                        let _ = tx.send(if newer(&o.version) { Update::Offered(o.version) } else { Update::None });
                    }
                });
            }
        }
        if std::mem::take(&mut g.update_wanted) {
            g.update_state = Update::Loading(0);
            self.go(move |tx| {
                let tell = |u| {
                    let _ = tx.send(u);
                };
                match ask(base, file) {
                    Some(o) if newer(&o.version) => match install(base, file, &o, &exe, &tell) {
                        Ok(()) => tell(Update::Ready(o.version)),
                        Err(e) => tell(Update::Failed(e.into())),
                    },
                    Some(_) => tell(Update::None),
                    None => tell(Update::Failed("Can't reach the download page".into())),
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
        let t = format!("version 1.2.3\n{sha} 10 other\n{sha} 42 mine\n");
        assert_eq!(manifest(&t, "mine"), Some(Offer { version: "1.2.3".into(), sha: sha.clone(), size: 42 }));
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
