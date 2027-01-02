//! Cutscene interpreter for `data/events.txt`.
use crate::data::*;
use crate::map::*;
use crate::world::*;

/// Somebody in a scene. They stand in for the real person, who is put back when it's over.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Actor {
    pub id: String,
    pub x: f32,
    pub y: f32,
    pub dir: Dir,
    /// Where they are walking to.
    pub to: Option<(f32, f32)>,
    /// How far through a step they are, for the drawing.
    pub walk: f32,
    pub moving: bool,
    /// A sign over their head, and the seconds it has left.
    pub emote: Option<(char, f32)>,
    pub speed: f32,
    /** What they are busy with, if anything. */
    pub act: Option<(crate::life::Doing, Dir)>,
    /// Off the ground, how high a leap goes and how far, and whether it is quick, or backwards.
    pub z: f32,
    pub hop: (f32, f32),
    pub swift: bool,
    pub back: bool,
    /// What is left of a cut, and whether it goes all the way round.
    pub swing: f32,
    pub spin: bool,
}
impl Actor {
    fn at(id: String, x: f32, y: f32, dir: Dir) -> Self {
        Actor {
            id,
            x,
            y,
            dir,
            to: None,
            walk: 0.0,
            moving: false,
            emote: None,
            speed: 48.0,
            act: None,
            z: 0.0,
            hop: (0.0, 1.0),
            swift: false,
            back: false,
            swing: 0.0,
            spin: false,
        }
    }
}
/// Scenery that only exists for the length of a scene.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Extra {
    pub kind: String,
    pub x: f32,
    pub y: f32,
    pub to: Option<(f32, f32)>,
    pub speed: f32,
}

/// People who pass through a story without moving in.
pub const STRANGERS: [(&str, &str, &str); 14] = [
    ("pell", "Mrs Pell", "skin:e4bc9c hair:bun haircol:b8b0a8 eye:5a6a5a top:vest topcol:9a6a44 under:f0e8d4 bottom:4a4644 acc:glasses,square,wrinkles,pencil,tilt-2,soft build:stout"),
    ("captain", "Captain Wray", "skin:a8704c hair:braid haircol:c8c4bc eye:4a6a6a top:coat topcol:6a3a34 under:f0e8d8 bottom:3a3a3c acc:hat_captain,earrings,square,keen,wrinkles,tilt2,smirk build:tall"),
    ("surveyor", "Mr Plimm", "skin:f0d0b4 hair:swept haircol:6a5a4a eye:5a6a6a top:coat topcol:6a6e68 under:f4f0e4 bottom:4a4a48 acc:glasses,bowtie,pencil,long,tilt-2,shy build:lanky"),
    ("tipping", "Mr Tipping", "skin:e8c4a4 hair:balding haircol:8c8880 eye:5a6a6a top:coat topcol:5c6460 under:f4f0e4 bottom:44464a acc:hat_top,glasses,bowtie,long,tilt3,soft build:lanky"),
    ("ada", "Ada Marlow", "skin:d8a888 hair:bun haircol:8a7a6a eye:4a6a5a top:coat topcol:5a7a6a under:f0e4cc bottom:4a4440 acc:scarf,satchel,round,wrinkles,tilt3,wistful build:adult"),
    ("elsie", "Elsie Marlow", "skin:e0b494 hair:pigtails haircol:a87a48 eye:4a6a5a top:dress topcol:c87850 under:f4ecd8 bottom:c87850 acc:freckles,gaptooth,roundeyes,round,tilt-4,grin build:child"),
    ("thomas", "Thomas Marlow", "skin:d8a888 hair:balding haircol:b0a898 eye:5a6a5a top:vest topcol:7a6a4a under:f0e8d4 bottom:4a4440 acc:beard,hat_flat,round,bignose,tilt2,soft build:stout"),
    ("marta", "Marta", "skin:8a5a3c hair:ponytail haircol:2e2420 eye:6a5a3a top:shirt topcol:b89048 under:f4ecd8 bottom:4a5a5a acc:neckerchief,badge,round,keen,tilt3,grin build:petite"),
    ("torsten", "Torsten Vey", "skin:e4c4a8 hair:tied haircol:e8e6e0 eye:e0a428 top:coat topcol:3c3836 under:5c4a3c bottom:34302e acc:twoswords,slash,stubble,square,thickbrow,keen,stern,tallboots,tilt4,masc build:broad"),
    // out of the feathers, and then in what her neighbours could spare
    ("princess", "Morwen", "skin:f0d2bc hair:flow haircol:a86a3c eye:4a8a66 top:dress topcol:2e6a50 under:e0c070 bottom:2e6a50 acc:circlet,gown,pearls,long,roundeyes,freckles,tilt-3,wistful,fem build:adult"),
    ("morwen", "Morwen", "skin:f0d2bc hair:braid haircol:a86a3c eye:4a8a66 top:sweater topcol:c08a48 under:f0e6d0 bottom:5c5648 acc:skirt,tallboots,long,roundeyes,freckles,tilt-3,soft,fem build:adult"),
    ("tom", "Tom Stone", "skin:d0a078 hair:crew haircol:5a4638 eye:5a5a4a top:vest topcol:7a5a40 under:e8dcc4 bottom:4a4440 acc:hat_flat,neckerchief,round,thickbrow,rosy,tilt-3,grin build:broad"),
    // from the new houses in Reedmere, and at school every morning
    ("lottie", "Lottie Teal", "skin:f0ccb0 hair:bob haircol:c8a468 eye:5a7a8a top:dress topcol:4a7a74 under:f4ecd8 bottom:4a7a74 acc:freckles,roundeyes,round,tilt-3,soft build:child"),
    ("wilf", "Wilf Coote", "skin:9a6a48 hair:curly haircol:4a342a eye:5a4a34 top:sweater topcol:5e8a8c under:f0e6d0 bottom:4e5a5e acc:gaptooth,roundeyes,round,tilt2,grin build:child"),
];
pub fn stranger(id: &str) -> Option<&'static (&'static str, &'static str, &'static str)> {
    STRANGERS.iter().find(|s| s.0 == id)
}

/// What is being said, or told, and the answers you may give.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Line {
    /// Nobody, if it is told and not said.
    pub who: Option<String>,
    pub mood: String,
    pub text: String,
    /// What the answer says, and the label in the script it goes to.
    pub choices: Vec<(String, String)>,
}

/// A scene while it plays. The commands a script may use are listed at the top of `events.txt`.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Scene {
    pub id: String,
    pub script: Vec<String>,
    /// The next line of the script.
    pub pc: usize,
    /// Seconds before going on.
    pub wait: f32,
    pub actors: Vec<Actor>,
    pub line: Option<Line>,
    /// How dark it is, from 0 to 1, and how dark it is getting.
    pub fade: f32,
    pub fade_to: f32,
    pub night: bool,
    pub petals: bool,
    pub music: Option<String>,
    pub extras: Vec<Extra>,
    /** Where the camera has been told to look. */
    pub look: Option<(f32, f32)>,
    /** Where the player has been told to walk. */
    pub walk: Option<(f32, f32)>,
    pub sky: Option<Weather>,
    pub hour: Option<f32>,
    /** Everything from this line of tiles down is under water. */
    pub flood: Option<(f32, f32)>,
    pub confetti: bool,
    pub fireworks: bool,
    /** Long ago: the colours of an old photograph. */
    pub past: bool,
    /** The player is only watching. */
    pub absent: bool,
    pub duel: crate::duel::Duel,
}

impl Scene {
    /// Has somebody brought a seat out to this tile?
    pub fn seat_at(&self, t: (i32, i32)) -> bool {
        self.extras.iter().any(|e| e.kind == "bench" && tile_at(e.x, e.y) == t)
    }
    /// A scene with its script, before anything has happened.
    pub(crate) fn new(id: &str, script: Vec<String>) -> Scene {
        Scene {
            id: id.into(),
            script,
            pc: 0,
            wait: 0.0,
            actors: vec![],
            line: None,
            fade: 0.0,
            fade_to: 0.0,
            night: false,
            petals: false,
            music: None,
            extras: vec![],
            look: None,
            walk: None,
            sky: None,
            hour: None,
            flood: None,
            confetti: false,
            fireworks: false,
            past: false,
            absent: false,
            duel: Default::default(),
        }
    }
}

fn dir(s: Option<&str>) -> Dir {
    match s {
        Some("up") => Dir::Up,
        Some("left") => Dir::Left,
        Some("right") => Dir::Right,
        _ => Dir::Down,
    }
}

impl World {
    /// Does a scene's condition hold?
    fn cond(&self, c: &[String]) -> bool {
        let a = c.get(1).map(|s| s.as_str()).unwrap_or("");
        match c[0].as_str() {
            "map" => self.p.map.key() == a,
            "fri" => self.weekday() == 4,
            "after" => self.day >= a.parse().unwrap(),
            "ch" => {
                let (n, k) = a.split_once(':').unwrap();
                self.tales_heard(npc_ix(n).unwrap()) as u32 >= k.parse::<u32>().unwrap()
            }
            // so many days after a scene made a note of the date
            "since" => {
                let (k, n) = a.split_once(':').unwrap();
                self.stats.get(k).is_some_and(|d| self.day >= d + n.parse::<u32>().unwrap())
            }
            "leg" => {
                let (e, k) = a.split_once(':').unwrap();
                self.errands.get(e).is_some_and(|v| v.0 == k.parse::<u32>().unwrap())
            }
            "ready" => self.not_yet().is_none(),
            "seen" => self.seen_events.contains(a),
            "flag" => self.flag(a),
            "noflag" => !self.flag(a),
            "thaw" => self.season() != 3,
            "season" => SEASONS[self.season()].eq_ignore_ascii_case(a),
            "day>=" => {
                if self.day < 28 && a.parse::<u32>().unwrap_or(99) < 10 {
                    self.dom() >= a.parse().unwrap_or(99)
                } else {
                    self.dom() >= a.parse().unwrap_or(99) || self.day >= 28 && a.parse::<u32>().unwrap_or(99) < 10
                }
            }
            "year>=" => self.year() >= a.parse().unwrap_or(99),
            // how far the vineyard has come: rows cleared or planted, and years in the rack
            "hill" => {
                let (k, n) = a.split_once(':').unwrap();
                let have = match k {
                    "cleared" => self.rows_cleared(),
                    "planted" => self.rows_planted(),
                    "bearing" => (0..11).filter(|i| self.bears(*i)).count() as u32,
                    _ => self.hill.wine.len() as u32,
                };
                have >= n.parse::<u32>().unwrap()
            }
            "rank" => self.rank() >= a.parse().unwrap_or(99),
            "hour" => {
                let (x, y) = a.split_once('-').unwrap();
                self.hour() >= x.parse().unwrap() && self.hour() < y.parse().unwrap()
            }
            "hearts" => {
                let (n, h) = a.split_once(':').unwrap();
                self.npcs[npc_ix(n).unwrap()].hearts() >= h.parse().unwrap()
            }
            x => panic!("unknown event condition {x}"),
        }
    }
    /// Scenes that only wait for the player to be somewhere at some hour: what, where, from and until when.
    pub fn scenes_waiting(&self) -> Vec<(&'static str, MapId, f32, f32)> {
        let mut v = vec![];
        for e in &DATA.events {
            let place = |c: &[String]| c[0] == "map" || c[0] == "hour";
            if e.manual || self.seen_events.contains(&e.id) || !e.conds.iter().all(|c| place(c) || self.cond(c)) {
                continue;
            }
            let get = |k: &str| e.conds.iter().find(|c| c[0] == k).map(|c| c[1].as_str());
            let Some(m) = get("map").and_then(MapId::from_key) else { continue };
            let (a, b) = get("hour").and_then(|h| h.split_once('-')).unwrap_or(("6", "26"));
            v.push((e.id.as_str(), m, a.parse().unwrap(), b.parse().unwrap()))
        }
        v
    }
    /// Starts the first scene whose conditions all hold. At most one begins at a time.
    pub fn check_events(&mut self) {
        if self.scene.is_some() || self.fest.is_some() || self.fishing.is_some() {
            return;
        }
        for e in &DATA.events {
            // the town's own story keeps to one scene a day, however long you have been away from it
            if e.conds.iter().any(|c| c[0] == "after") && self.stat("arc_day") == self.day {
                continue;
            }
            if e.manual || self.seen_events.contains(&e.id) || !e.conds.iter().all(|c| self.cond(c)) {
                continue;
            }
            if e.conds.iter().any(|c| c[0] == "after") {
                self.stats.insert("arc_day".into(), self.day);
            }
            self.start_event(&e.id);
            return;
        }
        if self.stat("wedding_day") > 0
            && self.day >= self.stat("wedding_day")
            && self.stat("fiance") > 0
            && self.p.spouse.is_none()
            && matches!(self.p.map, MapId::Farm | MapId::FarmHouse | MapId::Town)
            && (7.0..20.0).contains(&self.hour())
            && self.festival_today().is_none()
        {
            self.start_event("wedding");
        }
    }
    /// Starts a scene, whatever its conditions say, and counts it as seen.
    pub fn start_event(&mut self, id: &str) {
        let e = DATA.events.iter().find(|e| e.id == id).unwrap_or_else(|| panic!("event {id}"));
        self.seen_events.insert(id.into());
        self.p.act = None;
        self.fishing = None;
        let script = if id == "wedding" { self.wedding_script(&e.script) } else { e.script.clone() };
        self.scene = Some(Scene::new(id, script));
    }
    fn who(&self, s: &str) -> String {
        if s == "spouse" {
            DATA.npcs[(self.stat("fiance").max(1) - 1) as usize].id.clone()
        } else {
            s.into()
        }
    }

    /// The player has read the line, or picked an answer.
    pub fn scene_advance(&mut self, choice: usize) {
        let Some(s) = &mut self.scene else { return };
        if let Some(l) = s.line.take() {
            if let Some((_, lab)) = l.choices.get(choice) {
                if let Some(p) = s.script.iter().position(|x| x.strip_prefix("label ") == Some(lab)) {
                    s.pc = p
                }
            }
        }
    }

    /// Moves everybody on, then runs the script until it has to wait for something.
    pub(crate) fn tick_scene(&mut self, dt: f32) {
        let Some(mut s) = self.scene.take() else { return };
        let dt = dt * s.duel.pace;
        s.duel.tick(dt);
        s.fade += (s.fade_to - s.fade).clamp(-dt * 2.2, dt * 2.2);
        for a in &mut s.actors {
            a.moving = false;
            a.swing = (a.swing - dt).max(0.0);
            if let Some((_, t)) = &mut a.emote {
                *t -= dt;
                if *t <= 0.0 {
                    a.emote = None
                }
            }
            if let Some((tx, ty)) = a.to {
                let (dx, dy) = (tx - a.x, ty - a.y);
                let d = (dx * dx + dy * dy).sqrt();
                let st = a.speed * dt;
                a.moving = true;
                if d <= st {
                    a.x = tx;
                    a.y = ty;
                    a.to = None;
                    (a.z, a.swift, a.back) = (0.0, false, false)
                } else {
                    if !a.back {
                        a.dir = Dir::of(dx, dy)
                    }
                    let u = (1.0 - d / a.hop.1).clamp(0.0, 1.0);
                    a.z = a.hop.0 * 4.0 * u * (1.0 - u);
                    a.x += dx / d * st;
                    a.y += dy / d * st;
                    a.walk += st;
                }
            }
        }
        for e in &mut s.extras {
            if let Some((tx, ty)) = e.to {
                let (dx, dy) = (tx - e.x, ty - e.y);
                let (d, st) = ((dx * dx + dy * dy).sqrt(), e.speed * dt);
                if d <= st {
                    (e.x, e.y, e.to) = (tx, ty, None)
                } else {
                    e.x += dx / d * st;
                    e.y += dy / d * st
                }
            }
        }
        self.p.moving = false;
        if let Some((tx, ty)) = s.walk {
            let (dx, dy) = (tx - self.p.x, ty - self.p.y);
            let (d, st) = ((dx * dx + dy * dy).sqrt(), 54.0 * dt);
            if d <= st {
                (self.p.x, self.p.y) = (tx, ty);
                s.walk = None
            } else {
                self.p.dir = Dir::of(dx, dy);
                self.p.x += dx / d * st;
                self.p.y += dy / d * st;
                self.p.walk += st;
                self.p.moving = true
            }
        }
        if let Some((y, to)) = &mut s.flood {
            *y += (*to - *y).clamp(-dt * 70.0, dt * 70.0)
        }
        let busy = s.walk.is_some()
            || s.wait > 0.0
            || s.line.is_some()
            || s.actors.iter().any(|a| a.to.is_some())
            || (s.fade - s.fade_to).abs() > 0.01;
        s.wait -= dt;
        if busy {
            self.scene = Some(s);
            return;
        }
        let mut steps = 0;
        while s.pc < s.script.len() && steps < 200 {
            steps += 1;
            let line = s.script[s.pc].clone();
            s.pc += 1;
            let (cmd, rest) = line.split_once(' ').unwrap_or((&line, ""));
            let w: Vec<&str> = rest.split_whitespace().collect();
            let px =
                |a: &str| a.parse::<f32>().unwrap_or_else(|_| panic!("bad coordinate in event {}: {line}", s.id)) * TILE + 8.0;
            let py = |a: &str| a.parse::<f32>().unwrap() * TILE + 13.0;
            match cmd {
                "fade" => {
                    s.fade_to = if w[0] == "out" { 1.0 } else { 0.0 };
                    break;
                }
                "wait" => {
                    s.wait = w[0].parse().unwrap();
                    break;
                }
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
                    let ((x, y), d) = (self.clear_spot(px(w[1]), py(w[2])), dir(w.get(3).copied()));
                    // nobody stands on a rock that has rolled there since
                    let (m, t) = (self.p.map, tile_at(x, y));
                    if self.obj(m, t.0, t.1).is_some_and(Obj::debris) {
                        self.remove(m, t.0, t.1);
                    }
                    if id == "player" {
                        self.p.x = x;
                        self.p.y = y;
                        self.p.dir = d
                    } else {
                        s.actors.retain(|a| a.id != id);
                        s.actors.push(Actor::at(id, x, y, d));
                    }
                }
                // `move` waits for them to arrive; `go` and `run` let the script carry on until something else waits
                "move" | "go" | "run" => {
                    let t = self.clear_spot(px(w[1]), py(w[2]));
                    let id = self.who(w[0]);
                    if id == "player" {
                        s.walk = Some(t)
                    } else if let Some(a) = s.actors.iter_mut().find(|a| a.id == id) {
                        a.to = Some(t);
                        a.hop.0 = 0.0;
                        a.act = None;
                        a.speed = if cmd == "run" { 92.0 } else { 48.0 }
                    }
                    if cmd == "move" {
                        break;
                    }
                }
                "face" => {
                    let d = dir(w.get(1).copied());
                    if w[0] == "player" {
                        self.p.dir = d
                    } else if let Some(a) = s.actors.iter_mut().find(|a| a.id == w[0]) {
                        a.dir = d
                    }
                }
                "act" => {
                    let d = if w[1] == "stop" {
                        None
                    } else {
                        Some(
                            crate::life::Doing::named(w[1]).unwrap_or_else(|| panic!("nobody knows how to {} in {}", w[1], s.id)),
                        )
                    };
                    for a in s.actors.iter_mut().filter(|a| w[0] == "all" || a.id == w[0]) {
                        let to = w.get(2).map_or(a.dir, |x| dir(Some(x)));
                        a.act = d.map(|d| (d, to));
                        a.dir = to
                    }
                }
                // on whatever there is to sit on there, if there is anything
                "sit" => {
                    let (x, y) = if w[0] == "player" {
                        (self.p.x, self.p.y)
                    } else {
                        s.actors.iter().find(|a| a.id == w[0]).map_or((0.0, 0.0), |a| (a.x, a.y))
                    };
                    let t = tile_at(x, y);
                    let to = self.seat_at(self.p.map, t.0, t.1).or_else(|| s.seat_at(t).then_some(Dir::Down));
                    if let Some(to) = to {
                        if w[0] == "player" {
                            self.p.dir = to;
                            self.p.seat = Some((x, y))
                        } else if let Some(a) = s.actors.iter_mut().find(|a| a.id == w[0]) {
                            a.dir = to;
                            a.act = Some((crate::life::Doing::named(w[1]).unwrap(), to))
                        }
                    }
                }
                "look" => s.look = if w[0] == "player" { None } else { Some((px(w[0]), py(w[1]))) },
                "extra" => s.extras.push(Extra { kind: w[0].into(), x: px(w[1]), y: py(w[2]), to: None, speed: 0.0 }),
                "sail" => {
                    let t = (px(w[1]), py(w[2]));
                    let v = w.get(3).map_or(30.0, |v| v.parse().unwrap());
                    if let Some(e) = s.extras.iter_mut().find(|e| e.kind == w[0]) {
                        e.to = Some(t);
                        e.speed = v
                    }
                }
                "clear" => {
                    s.extras.retain(|e| e.kind != w[0]);
                    s.actors.retain(|a| a.id != w[0])
                }
                "mark" => _ = self.stats.insert(w[0].into(), self.day),
                "camp" => self.pitch_camp(),
                "under" => self.go_under(),
                "sky" => {
                    s.sky = Some(match w[0] {
                        "rain" => Weather::Rain,
                        "storm" => Weather::Storm,
                        "snow" => Weather::Snow,
                        "wind" => Weather::Wind,
                        "heat" => Weather::Heat,
                        _ => Weather::Sun,
                    })
                }
                "hour" => {
                    s.hour = Some(w[0].parse().unwrap());
                    s.night = false
                }
                "flood" => {
                    let y = w[0].parse::<f32>().unwrap() * TILE;
                    let from = s.flood.map_or(y, |f| f.0);
                    s.flood = Some((from, y))
                }
                "dry" => s.flood = None,
                "confetti" => s.confetti = true,
                "fireworks" => s.fireworks = true,
                "past" => {
                    s.past = w[0] == "on";
                    if !s.past {
                        s.absent = false
                    }
                }
                "hide" if w[0] == "player" => s.absent = true,
                "hide" if w[0] == "all" => s.actors.clear(),
                "hide" => s.actors.retain(|a| a.id != w[0]),
                "night" => s.night = true,
                "petals" => s.petals = true,
                "emote" => {
                    if let Some(a) = s.actors.iter_mut().find(|a| a.id == w[0]) {
                        a.emote = Some((w[1].chars().next().unwrap(), 1.2))
                    }
                    self.sfx("emote");
                    s.wait = 0.6;
                    break;
                }
                "say" | "narrate" | "choice" => {
                    let (who, text) = if cmd == "narrate" {
                        (None, rest)
                    } else {
                        let (a, b) = rest.split_once(' ').unwrap();
                        (Some(self.who(a)), b)
                    };
                    let mut parts = text.split('|');
                    let (mood, body) = crate::npc::split_mood(parts.next().unwrap());
                    let body = if body.trim().is_empty() { "..." } else { body };
                    let choices = parts
                        .map(|p| {
                            let (t, l) = p.rsplit_once('=').unwrap_or((p, ""));
                            (self.speak("", t), l.to_string())
                        })
                        .collect();
                    s.line = Some(Line { text: self.speak(who.as_deref().unwrap_or(""), body), who, mood, choices });
                    self.sfx("talk");
                    break;
                }
                "label" => {}
                // next to you, or wherever he is standing already
                "beside" => {
                    let (x, y) = (self.p.x, self.p.y);
                    let n = self.lodger().filter(|n| n.map == self.p.map && (n.x - x).abs() + (n.y - y).abs() < 60.0);
                    let (ax, ay) = n.map_or((x + 24.0, y), |n| (n.x, n.y));
                    s.actors.push(Actor::at(w[0].into(), ax, ay, Dir::of(x - ax, y - ay)));
                    self.p.dir = Dir::of(ax - x, ay - y)
                }
                "lodge" => {
                    self.stats.insert("hunter_stay_day".into(), self.day + 1);
                    self.stats.insert("hunter_stay_year".into(), self.year());
                }
                "hire" => {
                    if !self.hire() {
                        let l = format!("label {}", w[0]);
                        s.pc = s.script.iter().position(|x| *x == l).unwrap_or_else(|| panic!("no {l} in {}", s.id))
                    }
                }
                "unless" => {
                    if !self.flag(w[0]) {
                        let l = format!("label {}", w[1]);
                        s.pc = s.script.iter().position(|x| *x == l).unwrap_or_else(|| panic!("no {l} in {}", s.id))
                    }
                }
                // everybody who isn't on yet, each in their own chair at the inn
                "company" => {
                    for (n, x, y) in crate::life::SEATS {
                        let i = npc_ix(n).unwrap();
                        if self.npc_hidden(i) || s.actors.iter().any(|a| a.id == n) {
                            continue;
                        }
                        let act = Some((
                            if (x + y) % 3 == 0 { crate::life::Doing::Eat } else { crate::life::Doing::Drink },
                            if y < 7 { Dir::Up } else { Dir::Down },
                        ));
                        s.actors
                            .push(Actor { act, ..Actor::at(n.into(), x as f32 * TILE + 8.0, y as f32 * TILE + 13.0, Dir::Down) });
                    }
                }
                // everybody who isn't on yet, in rows round a spot, looking up at it
                "gather" => {
                    let (cx, cy): (i32, i32) = (w[0].parse().unwrap(), w[1].parse().unwrap());
                    let aisle = w.get(2).is_some();
                    let mut k = 0i32;
                    for (i, n) in DATA.npcs.iter().enumerate() {
                        if self.npc_hidden(i) || s.actors.iter().any(|a| a.id == n.id) {
                            continue;
                        }
                        while k < 200 {
                            let (row, col) = (k / 11, k % 11);
                            k += 1;
                            let (x, y) = (cx + (col - 5) * 2 + row % 2, cy + row * 2);
                            let taken = s.actors.iter().any(|a| {
                                (a.x - x as f32 * TILE - 8.0).abs() < 12.0 && (a.y - y as f32 * TILE - 13.0).abs() < 12.0
                            }) || self.p.tile() == (x, y);
                            if taken
                                || aisle && (x - cx - 1).abs() < 2
                                || self.map(self.p.map).is_solid(x, y)
                                || self.map(self.p.map).at(x, y) == G::Water
                            {
                                continue;
                            }
                            s.actors.push(Actor::at(n.id.clone(), x as f32 * TILE + 8.0, y as f32 * TILE + 13.0, Dir::Up));
                            break;
                        }
                    }
                }
                "goto" => {
                    let l = format!("label {}", w[0]);
                    s.pc = s.script.iter().position(|x| *x == l).unwrap_or_else(|| panic!("no {l} in {}", s.id))
                }
                "sfx" => {
                    let k = SFX.iter().find(|k| **k == w[0]).unwrap_or_else(|| panic!("unknown sfx {}", w[0]));
                    self.sfx(k);
                    s.wait = 0.25;
                    break;
                }
                "shake" => self.ev.push(Ev::Shake(w[0].parse().unwrap())),
                "flash" => {
                    self.ev.push(Ev::Flash(w[0].parse().unwrap()));
                    s.wait = 0.5;
                    break;
                }
                "music" => s.music = Some(w[0].into()),
                "give" => {
                    if w[1] != "0" {
                        self.give(Stack::new(it(w[0]), w[1].parse().unwrap()))
                    }
                }
                "take" => _ = self.p.take(it(w[0]), w[1].parse().unwrap()),
                "flag" => {
                    if w[0] == "married" {
                        self.wed()
                    }
                    self.flags.insert(w[0].into());
                }
                "unflag" => _ = self.flags.remove(w[0]),
                "errand" => self.hand_errand(w[0]),
                "quest" => {
                    if w[0] != "done" {
                        self.add_quest(w[0])
                    }
                    self.check_quests()
                }
                "heart" => self.add_points(npc_ix(w[0]).unwrap(), w[1].parse().unwrap()),
                "spell" => {
                    if !self.p.spells.iter().any(|x| x == w[0]) {
                        self.p.spells.push(w[0].into());
                        self.sfx("magic")
                    }
                }
                "max" => {
                    let v: f32 = w[1].parse().unwrap();
                    if w[0] == "stamina" {
                        self.p.max_stamina += v;
                        self.p.stamina += v
                    } else {
                        self.p.max_health += v;
                        self.p.health += v
                    }
                }
                "mana" => self.p.mana = (self.p.mana + w[0].parse::<f32>().unwrap()).min(self.p.max_mana),
                "renown" => self.add_renown(w[0].parse().unwrap()),
                // everybody to bed: the day is over, as if you had gone by yourself
                "rest" => {
                    self.check_quests();
                    if !self.freeze_time {
                        self.min = self.min.min(1439.0);
                        self.end_day(false)
                    }
                    return;
                }
                "end" => {
                    if matches!(s.id.as_str(), "date" | "anniversary") {
                        self.p.seat = None
                    }
                    self.check_quests();
                    if self.p.map == MapId::Mine && self.mine.is_none() {
                        self.p.map = MapId::FarmHouse
                    }
                    if matches!(s.id.as_str(), "rekindling" | "vesper_wakes" | "wedding") {
                        self.place_npcs_for_day()
                    }
                    // A tree may have grown where the script stood us: step to the nearest open tile.
                    if self.box_blocked(self.p.map, self.p.x, self.p.y, false) {
                        let (x, y) = self.p.tile();
                        let near = (1..12i32)
                            .flat_map(|d| {
                                (-d..=d)
                                    .flat_map(move |a| (-d..=d).map(move |b| (a, b)))
                                    .filter(move |(a, b)| a.abs().max(b.abs()) == d)
                            })
                            .map(|(a, b)| ((x + a) as f32 * TILE + 8.0, (y + b) as f32 * TILE + 12.0))
                            .find(|p| !self.box_blocked(self.p.map, p.0, p.1, false));
                        if let Some(p) = near {
                            (self.p.x, self.p.y) = p
                        }
                    }
                    // Carry on after the big ones wherever the script left us.
                    return;
                }
                x => match self.direct(&mut s, x, &w) {
                    Some(true) => break,
                    Some(false) => {}
                    None => panic!("unknown event command {x} in {}", s.id),
                },
            }
        }
        if s.pc >= s.script.len() && s.line.is_none() && s.wait <= 0.0 {
            return;
        }
        self.scene = Some(s);
    }
}

/// Every sound effect name used anywhere; the synthesiser must implement all of them.
pub const SFX: [&str; 65] = [
    "sit",
    "swim",
    "jump",
    "land",
    "splash",
    "door",
    "locked",
    "deny",
    "swing",
    "pour",
    "till",
    "plant",
    "harvest",
    "pickup",
    "chop",
    "treefall",
    "clink",
    "rockbreak",
    "break",
    "cut",
    "rustle",
    "place",
    "furnace",
    "chest",
    "charge",
    "eat",
    "gulp",
    "magic",
    "levelup",
    "fanfare",
    "quest",
    "coin",
    "ship",
    "craft",
    "sizzle",
    "donate",
    "talk",
    "heart",
    "emote",
    "clang",
    "flame",
    "bird",
    "whoosh",
    "bell",
    "cast",
    "plop",
    "bite",
    "hook",
    "reel",
    "catch",
    "ladder",
    "descend",
    "hit",
    "monsterdie",
    "hurt",
    "shoot",
    "cluck",
    "quack",
    "moo",
    "baa",
    "oink",
    "squeak",
    "ui_move",
    "ui_ok",
    "cheers",
];
