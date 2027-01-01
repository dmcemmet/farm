//! Nobody in a scene walks through the furniture.
use sim::data::*;
use sim::map::*;
use std::collections::BTreeMap;

/// Where, who, from, to, and, if the others wait for it, where they are.
type Walk = (MapId, String, (i32, i32), (i32, i32), Vec<(i32, i32)>);
type Who = BTreeMap<String, (i32, i32)>;
/// Every walk in a script, along every way through it: who, from where, to where, on which map.
fn walks(s: &[String], mut i: usize, mut m: Option<MapId>, mut at: Who, seen: &mut Vec<(usize, Who)>, out: &mut Vec<Walk>) {
    while i < s.len() {
        let l = s[i].as_str();
        let (c, rest) = l.split_once(' ').unwrap_or((l, ""));
        let w: Vec<&str> = rest.split_whitespace().collect();
        let n = |k: usize| w[k].parse::<f32>().unwrap() as i32;
        match c {
            "scene" => {
                m = MapId::from_key(w[0]);
                at.clear();
                at.insert("player".into(), (n(1), n(2)));
            }
            "place" => {
                at.insert(w[0].into(), (n(1), n(2)));
            }
            "hide" => {
                at.remove(w[0]);
            }
            "move" | "go" | "run" => {
                let to = (n(1), n(2));
                if let (Some(from), Some(m)) = (at.insert(w[0].into(), to), m) {
                    let others = at.iter().filter(|(n, _)| c == "move" && *n != w[0]).map(|(_, p)| *p).collect();
                    let v = (m, w[0].to_string(), from, to, others);
                    if !out.contains(&v) {
                        out.push(v)
                    }
                }
            }
            "label" => {
                if seen.contains(&(i, at.clone())) {
                    return;
                }
                seen.push((i, at.clone()))
            }
            "goto" | "choice" => {
                let to: Vec<&str> = if c == "goto" {
                    vec![w[0]]
                } else {
                    rest.split('|').skip(1).map(|r| r.rsplit_once('=').unwrap().1).collect()
                };
                for t in to {
                    let k = s.iter().position(|l| l.strip_prefix("label ") == Some(t)).unwrap_or_else(|| panic!("no label {t}"));
                    walks(s, k, m, at.clone(), seen, out)
                }
                return;
            }
            "end" => return,
            _ => {}
        }
        i += 1
    }
}

#[test]
fn nobody_walks_through_the_furniture() {
    let mut bad = vec![];
    for e in &DATA.events {
        let mut out = vec![];
        walks(&e.script, 0, None, Who::new(), &mut vec![], &mut out);
        for (m, who, a, b, others) in out {
            let map = static_map(m);
            let steps = ((b.0 - a.0).abs().max((b.1 - a.1).abs()) * 8).max(1);
            let hit: Vec<_> = (1..steps)
                .map(|k| {
                    let f = k as f32 / steps as f32;
                    ((a.0 as f32 + (b.0 - a.0) as f32 * f).round() as i32, (a.1 as f32 + (b.1 - a.1) as f32 * f).round() as i32)
                })
                .filter(|t| *t != a && *t != b && (map.is_solid(t.0, t.1) || others.contains(t)))
                .collect();
            if let Some(h) = hit.first() {
                bad.push(format!("{}: {who} on {} goes from {a:?} to {b:?} through {h:?}", e.id, m.key()))
            }
        }
    }
    for e in &DATA.events {
        let (mut m, mut at) = (None, Who::new());
        for (i, l) in e.script.iter().enumerate() {
            let w: Vec<&str> = l.split_whitespace().collect();
            let n = |k: usize| w[k].parse::<f32>().unwrap() as i32;
            let (who, t) = match w[0] {
                "scene" => {
                    m = MapId::from_key(w[1]);
                    at.clear();
                    ("player", (n(2), n(3)))
                }
                "place" | "move" | "go" | "run" => (w[1], (n(2), n(3))),
                "hide" => {
                    at.remove(w[1]);
                    continue;
                }
                _ => continue,
            };
            let Some(m) = m else { continue };
            let sits = e.script[i..].iter().take(12).any(|l| l.starts_with(&format!("act {who} ")));
            if static_map(m).is_solid(t.0, t.1) && !sits {
                bad.push(format!("{}: {who} on {} stands in something at {t:?}", e.id, m.key()))
            }
            at.insert(who.into(), t);
            // once everybody has been told where to go
            let more =
                e.script.get(i + 1).is_some_and(|l| l.starts_with("place ") || l.starts_with("go ") || l.starts_with("run "));
            if let Some((b, _)) = at.iter().find(|(b, p)| !more && **p == t && *b != who) {
                bad.push(format!("{}: {who} on {} stands on {b} at {t:?}", e.id, m.key()))
            }
        }
    }
    assert!(bad.is_empty(), "{}\n{}", bad.len(), bad.join("\n"))
}
