//! Stage fighting: what a script can ask for when two people, or one and something else, really go at each other.
use crate::event::Scene;
use crate::map::MapId;
use crate::world::*;
use crate::TILE;
use std::f32::consts::{FRAC_PI_2, TAU};

/// A feather, thrown.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Rag {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub life: f32,
}
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Duel {
    /// How dark it has got, and how dark it's getting.
    pub gloom: f32,
    pub gloom_to: f32,
    /// One is as it happens, and less is slower.
    pub pace: f32,
    /// The silver one is out.
    pub armed: bool,
    pub stance: String,
    /// The thing itself: what it's up to, and for how long already.
    pub beast: Option<String>,
    pub at: (f32, f32),
    pub to: Option<(f32, f32, f32)>,
    pub since: f32,
    /// White for a moment, where it has been hit.
    pub sore: f32,
    pub rags: Vec<Rag>,
    pub clock: f32,
    /// How close we are looking, and at what.
    pub zoom: f32,
    pub zoom_to: f32,
    pub focus: (f32, f32),
    /// He has drunk what he drinks before a fight.
    #[serde(default)]
    pub lit: bool,
}
impl Default for Duel {
    fn default() -> Self {
        Duel {
            gloom: 0.0,
            gloom_to: 0.0,
            pace: 1.0,
            armed: false,
            stance: String::new(),
            beast: None,
            at: (0.0, 0.0),
            to: None,
            since: 0.0,
            sore: 0.0,
            rags: vec![],
            clock: 0.0,
            zoom: 1.0,
            zoom_to: 1.0,
            focus: (0.0, 0.0),
            lit: false,
        }
    }
}
/// How long a cut takes.
pub const CUT: f32 = 0.34;

impl Duel {
    pub(crate) fn tick(&mut self, dt: f32) {
        self.clock += dt;
        self.zoom += (self.zoom_to - self.zoom) * (1.0 - (-dt / self.pace * 7.0).exp());
        if (self.zoom_to - self.zoom).abs() < 0.01 {
            self.zoom = self.zoom_to
        }
        self.since += dt;
        self.sore = (self.sore - dt).max(0.0);
        self.gloom += (self.gloom_to - self.gloom).clamp(-dt * 0.9, dt * 0.9);
        if let Some((x, y, v)) = self.to {
            let (dx, dy) = (x - self.at.0, y - self.at.1);
            let (d, st) = ((dx * dx + dy * dy).sqrt(), v * dt);
            if d <= st {
                (self.at, self.to) = ((x, y), None)
            } else {
                self.at = (self.at.0 + dx / d * st, self.at.1 + dy / d * st)
            }
        }
        for r in &mut self.rags {
            r.life -= dt;
            r.x += r.vx * dt;
            r.y += r.vy * dt;
        }
        self.rags.retain(|r| r.life > 0.0)
    }
}

impl World {
    /// One order from a script. `None` if it isn't one of these, or else whether the script waits for it.
    pub(crate) fn direct(&mut self, s: &mut Scene, cmd: &str, w: &[&str]) -> Option<bool> {
        let px = |a: &str| a.parse::<f32>().unwrap() * TILE + 8.0;
        let py = |a: &str| a.parse::<f32>().unwrap() * TILE + 13.0;
        let d = &mut s.duel;
        match cmd {
            "gloom" => d.gloom_to = w[0].parse().unwrap(),
            "pace" => d.pace = w[0].parse().unwrap(),
            // zoom how [x y]
            "zoom" => {
                d.zoom_to = w[0].parse().unwrap();
                if let [_, x, y] = w {
                    d.focus = (px(x), py(y) - 16.0)
                }
            }
            "stance" => d.stance = w[0].into(),
            "draw" => {
                d.armed = true;
                self.sfx("clang")
            }
            "lit" => d.lit = w[0] == "on",
            "sheathe" => d.armed = false,
            // beast what [x y [speed]]
            "beast" => {
                if let [_, x, y, rest @ ..] = w {
                    match rest {
                        [v] => d.to = Some((px(x), py(y), v.parse().unwrap())),
                        _ => d.at = (px(x), py(y)),
                    }
                }
                d.beast = (w[0] != "gone").then(|| w[0].to_string());
                d.since = 0.0
            }
            // fast, and not stopping to turn round; `leap` goes over things, and `fling` isn't meant
            "dash" | "leap" | "fling" => {
                let to = (px(w[1]), py(w[2]));
                let a = s.actors.iter_mut().find(|a| a.id == w[0]).unwrap_or_else(|| panic!("no {} on stage", w[0]));
                let far = ((to.0 - a.x).powi(2) + (to.1 - a.y).powi(2)).sqrt().max(1.0);
                a.hop = (w.get(3).map_or(0.0, |h| h.parse().unwrap()), far);
                a.swift = true;
                a.back = cmd == "fling";
                a.act = None;
                a.to = Some(to);
                a.speed = if cmd == "dash" { 330.0 } else { 210.0 };
                self.sfx(if cmd == "leap" { "jump" } else { "whoosh" });
                return Some(true);
            }
            "cut" => {
                if let Some(a) = s.actors.iter_mut().find(|a| a.id == w[0]) {
                    (a.swing, a.spin) = (CUT, w.get(1) == Some(&"spin"))
                }
                self.sfx("swing")
            }
            "strike" => {
                (d.sore, d.since) = (0.2, d.since);
                let (x, y) = d.at;
                self.ev.push(Ev::Fx("crit", self.p.map, x, y - 26.0));
                self.ev.push(Ev::Bits(x, y - 20.0, 0x74604e, 14));
                self.ev.push(Ev::Shake(0.3));
                self.sfx("hit")
            }
            "volley" => {
                let n: usize = w[0].parse().unwrap();
                let (x, y) = (d.at.0, d.at.1 - 26.0);
                let aim = s.actors.iter().find(|a| Some(&a.id.as_str()) == w.get(1)).map(|a| (a.y - 14.0 - y).atan2(a.x - x));
                for i in 0..n {
                    let a = match aim {
                        Some(a) => a + (i as f32 - (n - 1) as f32 / 2.0) * 0.16,
                        None => i as f32 / n as f32 * TAU + FRAC_PI_2,
                    };
                    let v = 120.0 + (i % 3) as f32 * 22.0;
                    d.rags.push(Rag { x, y, vx: a.cos() * v, vy: a.sin() * v * 0.8, life: 1.5 })
                }
                self.sfx("shoot")
            }
            "parry" => {
                let (x, y) = (d.at.0, d.at.1 - 24.0);
                for r in &mut d.rags {
                    let (dx, dy) = (x - r.x, y - r.y);
                    let l = (dx * dx + dy * dy).sqrt().max(1.0);
                    (r.vx, r.vy, r.life) = (dx / l * 300.0, dy / l * 300.0, l / 300.0);
                    self.ev.push(Ev::Fx("spark", self.p.map, r.x, r.y))
                }
                self.sfx("clang")
            }
            "fx" => {
                let k = ["hush", "slam", "flare", "blast", "crit"].into_iter().find(|k| *k == w[0]);
                self.ev.push(Ev::Fx(k.unwrap_or_else(|| panic!("no fx {}", w[0])), self.p.map, px(w[1]), py(w[2])))
            }
            _ => return None,
        }
        Some(false)
    }
    /// His eyes are shining: from the bottle until it's over.
    pub fn hunting(&self) -> bool {
        match &self.scene {
            Some(s) => s.duel.lit || self.p.map == MapId::Mine && s.duel.beast.is_some(),
            None => {
                self.p.map == MapId::Mine
                    && self.mine.as_ref().is_some_and(|m| m.kind == crate::mine::FloorKind::Under && m.friend.is_some())
            }
        }
    }
    /// A fight is on, and the words have stopped.
    pub fn duelling(&self) -> bool {
        self.p.map == MapId::Mine && self.scene.as_ref().is_some_and(|s| s.duel.beast.is_some())
    }
}
