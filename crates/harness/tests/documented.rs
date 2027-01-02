//! The code explains itself: every file, every type and every long function says what it is for.
use std::path::{Path, PathBuf};

/// Lines a function may have before it needs a word of explanation.
const LONG: usize = 40;

fn files(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(dir).unwrap() {
        let p = e.unwrap().path();
        if p.is_dir() {
            files(&p, out)
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p)
        }
    }
}

/// The name of the thing that begins on this line, and whether it is a function.
fn begins(l: &str) -> Option<(&str, bool)> {
    let mut l = l.trim_start();
    if let Some(r) = l.strip_prefix("pub") {
        l = r.strip_prefix("(crate)").or(r.strip_prefix("(super)")).unwrap_or(r).trim_start()
    }
    let (kind, rest) = l.split_once(' ')?;
    let name = rest.split(|c: char| !c.is_alphanumeric() && c != '_').next().filter(|n| !n.is_empty())?;
    match kind {
        "struct" | "enum" | "trait" => Some((name, false)),
        "fn" => Some((name, true)),
        _ => None,
    }
}

#[test]
fn everything_says_what_it_is() {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let mut all = vec![];
    for c in ["sim", "art", "game", "gpu", "app", "harness"] {
        files(&crates.join(c).join("src"), &mut all)
    }
    assert!(all.len() > 100, "only {} files: this is looking in the wrong place", all.len());
    let mut dumb = vec![];
    for p in &all {
        let text = std::fs::read_to_string(p).unwrap();
        let v: Vec<&str> = text.lines().collect();
        let name = p.strip_prefix(crates).unwrap().to_string_lossy().replace('\\', "/");
        if !v[0].starts_with("//!") {
            dumb.push(format!("{name} doesn't say what it is for"))
        }
        // one thing drawn or one page written, and the function is called after it
        let plain = name.starts_with("art/") || name.contains("/wiki/");
        for (i, l) in v.iter().enumerate() {
            let Some((what, function)) = begins(l) else { continue };
            let public = l.trim_start().starts_with("pub");
            if function {
                let edge = format!("{}}}", &l[..l.len() - l.trim_start().len()]);
                let n = v[i..].iter().position(|q| *q == edge).unwrap_or(0);
                if plain || n < LONG || matches!(what, "main" | "default") {
                    continue;
                }
            } else if !public {
                continue;
            }
            let above = v[..i].iter().rev().find(|q| !q.trim_start().starts_with("#["));
            if !above.is_some_and(|q| q.trim_start().starts_with("//") || q.trim_end().ends_with("*/")) {
                dumb.push(format!("{name}:{} {what}", i + 1))
            }
        }
    }
    assert!(dumb.is_empty(), "not explained:\n{}", dumb.join("\n"))
}
