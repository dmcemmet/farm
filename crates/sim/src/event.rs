//! Cutscene interpreter for `data/events.txt`.
use crate::data::*;
use crate::map::*;
use crate::world::*;

#[derive(Clone, Debug)]
pub struct Actor { pub id: String, pub x: f32, pub y: f32, pub dir: Dir, pub to: Option<(f32, f32)>, pub walk: f32, pub moving: bool, pub emote: Option<(char, f32)> }

#[derive(Clone, Debug, PartialEq)]
pub struct Line { pub who: Option<String>, pub mood: String, pub text: String, pub choices: Vec<(String, String)> }

#[derive(Clone, Debug)]
pub struct Scene {
    pub id: String,
    pub script: Vec<String>,
    pub pc: usize,
    pub wait: f32,
    pub actors: Vec<Actor>,
    pub line: Option<Line>,
    pub fade: f32,
    pub fade_to: f32,
    pub night: bool,
    pub petals: bool,
    pub music: Option<String>,
}

fn dir(s: Option<&str>) -> Dir {
    match s { Some("up") => Dir::Up, Some("left") => Dir::Left, Some("right") => Dir::Right, _ => Dir::Down }
}

impl World {
    fn cond(&self, c: &[String]) -> bool {
        let a = c.get(1).map(|s| s.as_str()).unwrap_or("");
        match c[0].as_str() {
            "map" => self.p.map.key() == a,
            "fri" => self.weekday() == 4,
            "after" => self.day >= a.parse().unwrap(),
            "seen" => self.seen_events.contains(a),
            "flag" => self.flag(a),
            "noflag" => !self.flag(a),
            "season" => SEASONS[self.season()].eq_ignore_ascii_case(a),
            "day>=" => if self.day < 28 && a.parse::<u32>().unwrap_or(99) < 10 { self.dom() >= a.parse().unwrap_or(99) } else { self.dom() >= a.parse().unwrap_or(99) || self.day >= 28 && a.parse::<u32>().unwrap_or(99) < 10 },
            "year>=" => self.year() >= a.parse().unwrap_or(99),
            "rank" => self.rank() >= a.parse().unwrap_or(99),
            "hour" => { let (x, y) = a.split_once('-').unwrap(); self.hour() >= x.parse().unwrap() && self.hour() < y.parse().unwrap() }
            "hearts" => { let (n, h) = a.split_once(':').unwrap(); self.npcs[npc_ix(n).unwrap()].hearts() >= h.parse().unwrap() }
            x => panic!("unknown event condition {x}"),
        }
    }
    pub fn check_events(&mut self) {
        if self.scene.is_some() || self.fest.is_some() || self.fishing.is_some() { return }
        for e in &DATA.events {
            if e.manual || self.seen_events.contains(&e.id) || !e.conds.iter().all(|c| self.cond(c)) { continue }
            self.start_event(&e.id);
            return;
        }
        if self.stat("wedding_day") > 0 && self.day >= self.stat("wedding_day") && self.stat("fiance") > 0 && self.p.spouse.is_none() {
            self.start_event("wedding");
        }
    }
    pub fn start_event(&mut self, id: &str) {
        let e = DATA.events.iter().find(|e| e.id == id).unwrap_or_else(|| panic!("event {id}"));
        self.seen_events.insert(id.into());
        self.p.act = None;
        self.fishing = None;
        self.scene = Some(Scene { id: id.into(), script: e.script.clone(), pc: 0, wait: 0.0, actors: vec![], line: None, fade: 0.0, fade_to: 0.0, night: false, petals: false, music: None });
    }
    fn who(&self, s: &str) -> String {
        if s == "spouse" { DATA.npcs[(self.stat("fiance").max(1) - 1) as usize].id.clone() } else { s.into() }
    }

    pub fn scene_advance(&mut self, choice: usize) {
        let Some(s) = &mut self.scene else { return };
        if let Some(l) = s.line.take() {
            if let Some((_, lab)) = l.choices.get(choice) {
                if let Some(p) = s.script.iter().position(|x| x.strip_prefix("label ") == Some(lab)) { s.pc = p }
            }
        }
    }

    pub(crate) fn tick_scene(&mut self, dt: f32) {
        let Some(mut s) = self.scene.take() else { return };
        s.fade += (s.fade_to - s.fade).clamp(-dt * 2.2, dt * 2.2);
        for a in &mut s.actors {
            a.moving = false;
            if let Some((_, t)) = &mut a.emote { *t -= dt; if *t <= 0.0 { a.emote = None } }
            if let Some((tx, ty)) = a.to {
                let (dx, dy) = (tx - a.x, ty - a.y);
                let d = (dx * dx + dy * dy).sqrt();
                let st = 48.0 * dt;
                a.moving = true;
                if d <= st { a.x = tx; a.y = ty; a.to = None } else {
                    a.dir = Dir::of(dx, dy);
                    a.x += dx / d * st;
                    a.y += dy / d * st;
                    a.walk += st;
                }
            }
        }
        let busy = s.wait > 0.0 || s.line.is_some() || s.actors.iter().any(|a| a.to.is_some()) || (s.fade - s.fade_to).abs() > 0.01;
        s.wait -= dt;
        if busy { self.scene = Some(s); return }
        let mut steps = 0;
        while s.pc < s.script.len() && steps < 200 {
            steps += 1;
            let line = s.script[s.pc].clone();
            s.pc += 1;
            let (cmd, rest) = line.split_once(' ').unwrap_or((&line, ""));
            let w: Vec<&str> = rest.split_whitespace().collect();
            let px = |a: &str| a.parse::<f32>().unwrap_or_else(|_| panic!("bad coordinate in event {}: {line}", s.id)) * TILE + 8.0;
            let py = |a: &str| a.parse::<f32>().unwrap() * TILE + 13.0;
            match cmd {
                "fade" => { s.fade_to = if w[0] == "out" { 1.0 } else { 0.0 }; break }
                "wait" => { s.wait = w[0].parse().unwrap(); break }
                "scene" => {
                    let m = MapId::from_key(w[0]).unwrap();
                    self.p.map = m;
                    self.p.x = px(w[1]);
                    self.p.y = py(w[2]);
                    self.p.swim = false;
                    self.p.z = 0.0;
                    self.warp_cool = 0.6;
                    self.ev.push(Ev::Warp);
                }
                "place" => {
                    let id = self.who(w[0]);
                    let (x, y, d) = (px(w[1]), py(w[2]), dir(w.get(3).copied()));
                    if id == "player" { self.p.x = x; self.p.y = y; self.p.dir = d } else {
                        s.actors.retain(|a| a.id != id);
                        s.actors.push(Actor { id, x, y, dir: d, to: None, walk: 0.0, moving: false, emote: None });
                    }
                }
                "move" => {
                    let t = (px(w[1]), py(w[2]));
                    let id = self.who(w[0]);
                    if let Some(a) = s.actors.iter_mut().find(|a| a.id == id) { a.to = Some(t) }
                    break;
                }
                "hide" => s.actors.retain(|a| a.id != w[0]),
                "night" => s.night = true,
                "petals" => s.petals = true,
                "emote" => { if let Some(a) = s.actors.iter_mut().find(|a| a.id == w[0]) { a.emote = Some((w[1].chars().next().unwrap(), 1.2)) } self.sfx("emote"); s.wait = 0.6; break }
                "say" | "narrate" | "choice" => {
                    let (who, text) = if cmd == "narrate" { (None, rest) } else { let (a, b) = rest.split_once(' ').unwrap(); (Some(self.who(a)), b) };
                    let mut parts = text.split('|');
                    let (mood, body) = crate::npc::split_mood(parts.next().unwrap());
                    let body = if body.trim().is_empty() { "..." } else { body };
                    let choices = parts.map(|p| { let (t, l) = p.rsplit_once('=').unwrap_or((p, "")); (t.replace('@', &self.p.name), l.to_string()) }).collect();
                    s.line = Some(Line { who, mood, text: body.replace('@', &self.p.name), choices });
                    self.sfx("talk");
                    break;
                }
                "label" => {}
                "goto" => { let l = format!("label {}", w[0]); s.pc = s.script.iter().position(|x| *x == l).unwrap_or_else(|| panic!("no {l} in {}", s.id)) }
                "sfx" => { let k = SFX.iter().find(|k| **k == w[0]).unwrap_or_else(|| panic!("unknown sfx {}", w[0])); self.sfx(k); s.wait = 0.25; break }
                "shake" => self.ev.push(Ev::Shake(w[0].parse().unwrap())),
                "flash" => { self.ev.push(Ev::Flash(w[0].parse().unwrap())); s.wait = 0.5; break }
                "music" => s.music = Some(w[0].into()),
                "give" => if w[1] != "0" { self.give(Stack::new(it(w[0]), w[1].parse().unwrap())) },
                "flag" => {
                    if w[0] == "married" { self.p.spouse = Some(self.stat("fiance") as usize - 1) }
                    self.flags.insert(w[0].into());
                }
                "quest" => { if w[0] != "done" { self.add_quest(w[0]) } self.check_quests() }
                "heart" => self.add_points(npc_ix(w[0]).unwrap(), w[1].parse().unwrap()),
                "spell" => if !self.p.spells.iter().any(|x| x == w[0]) { self.p.spells.push(w[0].into()); self.sfx("magic") },
                "max" => { let v: f32 = w[1].parse().unwrap(); if w[0] == "stamina" { self.p.max_stamina += v; self.p.stamina += v } else { self.p.max_health += v; self.p.health += v } }
                "mana" => self.p.mana = (self.p.mana + w[0].parse::<f32>().unwrap()).min(self.p.max_mana),
                "renown" => self.add_renown(w[0].parse().unwrap()),
                "end" => {
                    self.check_quests();
                    if self.p.map == MapId::Mine && self.mine.is_none() { self.p.map = MapId::FarmHouse }
                    if matches!(s.id.as_str(), "rekindling" | "vesper_wakes" | "wedding") { self.place_npcs_for_day() }
                    // A tree may have grown where the script stood us: step to the nearest open tile.
                    if self.box_blocked(self.p.map, self.p.x, self.p.y, false) {
                        let (x, y) = self.p.tile();
                        let near = (1..12i32).flat_map(|d| (-d..=d).flat_map(move |a| (-d..=d).map(move |b| (a, b))).filter(move |(a, b)| a.abs().max(b.abs()) == d))
                            .map(|(a, b)| ((x + a) as f32 * TILE + 8.0, (y + b) as f32 * TILE + 12.0))
                            .find(|p| !self.box_blocked(self.p.map, p.0, p.1, false));
                        if let Some(p) = near { (self.p.x, self.p.y) = p }
                    }
                    // Carry on after the big ones wherever the script left us.
                    return;
                }
                x => panic!("unknown event command {x} in {}", s.id),
            }
        }
        if s.pc >= s.script.len() && s.line.is_none() && s.wait <= 0.0 { return }
        self.scene = Some(s);
    }
}

/// Every sound effect name used anywhere; the synthesiser must implement all of them.
pub const SFX: [&str; 67] = [
    "step_grass", "step_stone", "step_wood", "swim", "jump", "land", "splash", "door", "locked", "deny", "swing", "pour", "till", "plant", "harvest",
    "pickup", "chop", "treefall", "clink", "rockbreak", "break", "cut", "rustle", "place", "furnace", "chest", "charge", "eat", "gulp", "magic",
    "levelup", "fanfare", "quest", "coin", "ship", "craft", "sizzle", "donate", "talk", "heart", "emote", "clang", "flame", "bird", "whoosh", "bell",
    "cast", "plop", "bite", "hook", "reel", "catch", "ladder", "descend", "hit", "monsterdie", "hurt", "shoot", "cluck", "quack", "moo", "baa", "oink", "squeak",
    "ui_move", "ui_ok", "cheers",
];
