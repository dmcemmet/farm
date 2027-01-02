//! The Undersluice: the drains between the mine and the fen. One floor, built by hand, and always the same. Three wheels
//! say how high the water stands, and where it stands says where you can walk.
use super::minds::Out;
use super::*;

/// Its number as a floor. Nothing that is dug goes past 100.
pub const SLUICE: u32 = 102;
/// Which two heights each wheel moves the water between: 0 is low, 2 is high.
pub const WHEELS: [[u32; 2]; 3] = [[1, 2], [2, 0], [0, 1]];
/// Where the three wheels stand, each against the wall above it.
pub const AT: [(i32, i32); 3] = [(10, 8), (36, 6), (28, 26)];
/// The lever that lifts the portcullis, and the portcullis.
pub const LEVER: (i32, i32) = (31, 26);
pub const GRATE: (i32, i32) = (21, 31);
/// The pool she lives in, in tiles, and the paddles that empty it.
pub const POOL: (i32, i32, i32, i32) = (47, 9, 7, 9);
pub const PADDLES: [(i32, i32); 2] = [(44, 5), (55, 5)];
/// The gate at the head of the pool, which ends it.
pub const GATE: (i32, i32) = (49, 5);
/// Where the chapel bell has lain for thirty years.
pub const BELL: (i32, i32) = (50, 13);
/// How long the pool stays empty, and how long a paddle takes to be ready again.
pub const DRAINED: f32 = 8.0;
pub const READY: f32 = 20.0;
const START: (i32, i32) = (6, 28);
const CHESTS: [((i32, i32), &str, u32); 3] =
    [((15, 34), "gold_bar", 6), ((5, 9), "heart_crystal", 1), ((39, 27), "stamina_fruit", 1)];

/// The drains with the water at a height, the portcullis up or down, and her pool full or empty.
pub fn drains(level: u32, up: bool, dry: bool) -> (Map, (i32, i32)) {
    let mut m = Map::blank(MapId::Mine, 60, 42, G::CaveWall);
    m.biome = 1;
    m.style = "drain".into();
    let ledge = |m: &mut Map, x, y, w, h| m.rect(x, y, w, h, G::CaveFloor);
    // the bottom of a channel, a walk just above it, and two sorts of raft
    let trench = |m: &mut Map, x, y, w, h| m.rect(x, y, w, h, if level == 0 { G::Dirt } else { G::Water });
    let walk = |m: &mut Map, x, y, w, h| m.rect(x, y, w, h, if level < 2 { G::Dirt } else { G::Water });
    let raft = |m: &mut Map, at: u32, x, y, w, h| m.rect(x, y, w, h, if level == at { G::Plank } else { G::Water });

    // where you come in, with a strong-room over the drain
    ledge(&mut m, 4, 28, 14, 8);
    trench(&mut m, 9, 32, 9, 1);
    trench(&mut m, 9, 33, 1, 3);
    // up the overflow to the settling room
    walk(&mut m, 13, 18, 3, 10);
    ledge(&mut m, 4, 8, 14, 10);
    raft(&mut m, 2, 4, 11, 5, 2);
    raft(&mut m, 2, 8, 8, 1, 3);
    trench(&mut m, 4, 14, 7, 2);
    // over the rafts to the screens
    m.rect(18, 9, 8, 6, G::Water);
    raft(&mut m, 2, 18, 11, 8, 2);
    ledge(&mut m, 26, 6, 14, 10);
    m.rect(29, 9, 6, 4, G::Water);
    // down the main to the pump room, and its store
    trench(&mut m, 31, 16, 3, 10);
    ledge(&mut m, 26, 26, 15, 10);
    trench(&mut m, 36, 26, 1, 4);
    trench(&mut m, 36, 29, 5, 1);
    m.rect(28, 33, 6, 2, G::Water);
    // the short way back
    ledge(&mut m, 18, 30, 8, 2);
    // out by the raft that only lies right at half water
    m.rect(41, 29, 5, 5, G::Water);
    raft(&mut m, 1, 41, 31, 5, 2);
    ledge(&mut m, 46, 28, 9, 8);
    ledge(&mut m, 49, 20, 3, 8);
    // and she has the gate room
    ledge(&mut m, 44, 6, 13, 14);
    let (x, y, w, h) = POOL;
    m.rect(x, y, w, h, if dry { G::Dirt } else { G::Water });

    m.warps.push(Warp { x: START.0, y: START.1 - 1, to: MapId::Fen, tx: fen::CULVERT.0 + 1, ty: fen::CULVERT.1 + 2 });
    m.set(START.0, START.1 - 1, G::CaveFloor);
    m.prop("mineexit", START.0, START.1 - 1, 1, 1, false);
    for (k, (x, y)) in AT.into_iter().enumerate() {
        m.prop("drainwheel", x, y - 1, 2, 1, true).var = k as u32
    }
    m.prop("drainlever", LEVER.0, LEVER.1 - 1, 1, 1, true).var = up as u32;
    if !up {
        m.prop("portcullis", GRATE.0, GRATE.1 - 1, 1, 2, true);
    }
    for (x, y) in PADDLES {
        m.prop("paddle", x, y, 1, 1, true);
    }
    m.prop("sluicegate", GATE.0, GATE.1, 3, 1, true);
    for (x, y) in [(4, 31), (17, 29), (27, 15), (39, 15), (25, 30), (46, 35), (54, 28)] {
        if m.at(x, y) == G::CaveFloor {
            m.prop("drainlamp", x, y, 1, 1, true);
        }
    }
    m.prop("drainmark", 53, 27, 1, 1, true);
    for (x, y) in [(8, 27), (22, 29), (34, 25), (47, 27)] {
        if m.at(x, y) == G::CaveWall {
            m.prop("waterstaff", x, y, 1, 1, true).var = level;
        }
    }
    (m, START)
}

impl World {
    pub fn in_drains(&self) -> bool {
        self.mine.as_ref().is_some_and(|m| m.kind == FloorKind::Sluice)
    }
    /// How high the water stands. It was at half the first time anybody went down there again.
    pub fn water_mark(&self) -> u32 {
        self.stats.get("sluice_mark").copied().unwrap_or(1).min(2)
    }
    /// A number for how the drains look just now, for whoever keeps pictures of them.
    pub fn drain_look(&self) -> u32 {
        if self.in_drains() {
            1 + self.water_mark() + 3 * self.pool_dry() as u32
        } else {
            0
        }
    }
    /// Is her pool empty? For good, once she has gone.
    fn pool_dry(&self) -> bool {
        self.flag("eel_gone") || self.mine.as_ref().is_some_and(|m| m.mons.iter().any(|m| m.k().id == "eel" && m.fed > 0.0))
    }
    pub(crate) fn drain_plan(&self) -> (Map, (i32, i32)) {
        let (mut m, s) = drains(self.water_mark(), self.flag("sluice_grate"), self.pool_dry());
        if self.flag("eel_gone") && !self.flag("bell_found") {
            m.prop("chapelbell", BELL.0, BELL.1, 2, 2, true);
        }
        (m, s)
    }
    /// In at the culvert, if anybody has shown you that it opens.
    pub(crate) fn try_culvert(&mut self) {
        if !self.flag("sluice_open") {
            return self.toast("A brick arch with an iron grate across it. Cold air comes out, and it smells of pennies.");
        }
        self.enter_drains()
    }
    /// Goes down into the drains, with the water where you left it.
    pub fn enter_drains(&mut self) {
        let mut r = Rng::mix(&[self.seed, self.day as u64, SLUICE as u64, 9]);
        let (map, start) = self.drain_plan();
        self.drops.retain(|d| d.map != MapId::Mine);
        self.objs.insert(MapId::Mine, Default::default());
        for (k, (p, i, n)) in CHESTS.into_iter().enumerate() {
            if !self.flag(&format!("sluice_chest{k}")) {
                self.put(MapId::Mine, p.0, p.1, Obj::Treasure(Stack::new(it(i), n)))
            }
        }
        let kind = |k: &str| MONSTERS.iter().position(|m| m.id == k).unwrap();
        let mut mons = vec![];
        // once the gate is shut there's nothing down there but drips
        if !self.flag("sluice_shut") {
            for (k, p) in [
                ("snapper", (7, 14)),
                ("snapper", (31, 10)),
                ("snapper", (30, 33)),
                ("snapper", (43, 29)),
                ("rustball", (14, 11)),
                ("rustball", (36, 14)),
                ("rustball", (38, 33)),
                ("silter", (32, 19)),
                ("silter", (32, 23)),
                ("silter", (14, 22)),
                ("silter", (12, 32)),
                ("crab", (6, 16)),
                ("crab", (27, 8)),
            ] {
                let mut m = spawn(kind(k), p, SLUICE, &mut r);
                m.home = (m.x, m.y);
                mons.push(m)
            }
            if !self.flag("eel_gone") {
                let mut m = spawn(kind("eel"), (50, 13), SLUICE, &mut r);
                m.hp = ((self.best_blade() * 17.0) as i32).clamp(1700, 6000);
                m.max = m.hp;
                (m.state, m.t, m.home) = (GONE, 2.0, (m.x, m.y));
                mons.push(m)
            }
        }
        self.mine = Some(Box::new(Mine {
            floor: SLUICE,
            map,
            mons,
            shots: vec![],
            bolts: vec![],
            count: 0,
            stop: 0.0,
            kind: FloorKind::Sluice,
            ladder: true,
            start,
            friend: None,
            spared: false,
        }));
        self.warp(MapId::Mine, start.0, start.1);
        self.warp_cool = 0.8;
        self.p.dir = Dir::Down;
        if self.flags.insert("sluice_seen".into()) {
            self.ev.push(Ev::Note("Brick, and black water, and a noise like somebody breathing through a straw.\n\nThere's an iron wheel on the wall somewhere ahead. You can tell by the way that the whole place hums.".into()))
        }
        self.sfx("descend")
    }
    /// Everything as it is now that the water has moved. Whoever would be standing in it steps out.
    fn redraw_drains(&mut self) {
        let (map, _) = self.drain_plan();
        let Some(m) = &mut self.mine else { return };
        m.map = map;
        if self.map(MapId::Mine).at(self.p.tile().0, self.p.tile().1) == G::Water {
            let (px, py) = self.p.tile();
            let m = &self.mine.as_ref().unwrap().map;
            let dry = (0..m.w * m.h)
                .map(|i| (i % m.w, i / m.w))
                .filter(|t| m.at(t.0, t.1) == G::CaveFloor && !m.is_solid(t.0, t.1))
                .min_by_key(|t| ((t.0 - px).pow(2) + (t.1 - py).pow(2), *t));
            if let Some(t) = dry {
                (self.p.x, self.p.y) = (t.0 as f32 * TILE + 8.0, t.1 as f32 * TILE + 11.0);
                self.p.kick = (0.0, 0.0);
                self.ev.push(Ev::Fx("splash", MapId::Mine, self.p.x, self.p.y));
            }
        }
    }
    /// Turns a wheel, and the water goes to the other of its two heights.
    pub(crate) fn turn_wheel(&mut self, k: usize) {
        let [a, b] = WHEELS[k % 3];
        let now = self.water_mark();
        let to = if now == a { b } else { a };
        self.stats.insert("sluice_mark".into(), to);
        self.redraw_drains();
        self.sfx("clang");
        self.ev.push(Ev::Shake(0.5));
        self.toast(match to {
            0 => "The wheel groans round. The water drops, right to the bottom of the channels.",
            1 if now == 2 => "The wheel groans round. The water drops by half.",
            1 => "The wheel groans round. The water comes up by half.",
            _ => "The wheel groans round. The water comes up to the edge, and the rafts with it.",
        })
    }
    pub(super) fn open_drain_chest(&mut self, p: (i32, i32)) {
        if let Some(k) = CHESTS.iter().position(|c| c.0 == p) {
            self.flags.insert(format!("sluice_chest{k}"));
        }
    }
    /// What the button does at the wheels, the lever, the paddles and the gate.
    pub(crate) fn drain_prop(&mut self, kind: &str, x: i32, y: i32) {
        match kind {
            "drainwheel" => {
                let k = self.prop_at(MapId::Mine, x, y).map_or(0, |p| p.var as usize);
                self.turn_wheel(k)
            }
            "drainlever" => {
                if self.flags.insert("sluice_grate".into()) {
                    self.redraw_drains();
                    self.sfx("clang");
                    self.toast("Chains run in the wall. Somewhere to the west a portcullis goes up.")
                } else {
                    self.toast("It's rusted where it is. The portcullis won't come down again.")
                }
            }
            "portcullis" => self.toast("Iron bars, as thick as your wrist. There's a lever for it, but it isn't on this side."),
            "waterstaff" => self.toast(
                [
                    "A painted staff to measure the water by. It's right down at the lowest mark.",
                    "A painted staff to measure the water by. It's at the middle mark.",
                    "A painted staff to measure the water by. It's up at the top mark.",
                ][self.water_mark() as usize],
            ),
            "drainmark" => self.ev.push(Ev::Note(
                "Somebody has scratched the brick with a nail, in a hurry.\n\n'T. STONE. I OPENED IT. THE WHEEL HAS BROKE IN MY HAND AND I CAN'T SHUT IT. SOMEBODY SHUT IT.'".into(),
            )),
            "paddle" => self.pull_paddle(),
            "chapelbell" => {
                let s = Stack::new(it("chapel_bell"), 1);
                if !self.p.has_room(&s) {
                    return self.toast("Your bag is full.");
                }
                self.give(s);
                self.flags.insert("bell_found".into());
                self.redraw_drains();
                self.sfx("bell");
                self.ev.push(Ev::Note("It says REEDMERE round the rim, and a date. There isn't a speck of rust on it.\n\nShe must have been polishing it with her side, every day, for thirty years.".into()))
            }
            "sluicegate" => self.shut_gate(),
            _ => {}
        }
    }
    fn pull_paddle(&mut self) {
        let Some(e) = self.mine.as_mut().and_then(|m| m.mons.iter_mut().find(|m| m.k().id == "eel")) else {
            return self.toast("The pool's empty already.");
        };
        if e.cool > 0.0 {
            self.sfx("deny");
            return self.toast("It won't move yet. You can hear the cistern filling up again.");
        }
        (e.fed, e.cool, e.z) = (DRAINED, READY, 0.0);
        (e.x, e.y) = e.home;
        (e.state, e.t, e.len, e.what) = (REST, DRAINED, DRAINED, 0);
        self.redraw_drains();
        self.sfx("clang");
        self.ev.push(Ev::Shake(0.8));
        self.toast("You haul on the paddle, and the whole pool goes down with a roar.")
    }
    /// Shuts the gate for good, if you have got everything that it takes.
    fn shut_gate(&mut self) {
        if self.flag("sluice_shut") {
            return self.toast("It's shut. There's one more drip, and then it's quiet.");
        }
        if !self.flag("eel_gone") {
            return self.toast(
                "The gate. There's a square iron pin where the wheel should go, and something large in the pool behind you.",
            );
        }
        if self.p.count(it("sluice_wheel")) == 0 {
            return self.toast("There's a square iron pin where the wheel should go. Emeric has got the wheel.");
        }
        if !self.flag("bell_found") {
            return self.toast(
                "Not yet. There's something round and bright at the bottom of the pool, and you can't very well leave it here.",
            );
        }
        self.p.take(it("sluice_wheel"), 1);
        self.flags.insert("sluice_shut".into());
        if let Some(m) = &mut self.mine {
            m.mons.clear();
            m.shots.clear()
        }
        self.sfx("clang");
        self.ev.push(Ev::Shake(1.0));
        self.ev.push(Ev::Note("Emeric's wheel goes on to the pin as if it had never been off it. You lean on it. It doesn't move, and it doesn't move, and then it does.\n\nAll round you the drains go quiet, one after another.\n\nThen you hear it from a long way off, outside. It sounds like a very big bath.".into()))
    }
    /// Seconds off her clock, and the pool filling up again behind it.
    pub(super) fn tick_drains(&mut self, dt: f32) {
        if !self.in_drains() {
            return;
        }
        let Some(m) = &mut self.mine else { return };
        let Some(e) = m.mons.iter_mut().find(|m| m.k().id == "eel") else { return };
        e.cool = (e.cool - dt).max(0.0);
        if e.fed > 0.0 {
            e.fed -= dt;
            if e.fed <= 0.0 {
                e.fed = 0.0;
                (e.x, e.y) = e.home;
                e.go(GONE, 1.0);
                self.redraw_drains();
                self.ev.push(Ev::Shake(0.4))
            }
        }
    }
    /// She has had enough of it. Nobody has to die of this.
    pub(super) fn eel_goes(&mut self, x: f32, y: f32) {
        self.flags.insert("eel_gone".into());
        for _ in 0..3 {
            self.ev.push(Ev::Fx("splash", MapId::Mine, x, y))
        }
        self.redraw_drains();
        self.ev.push(Ev::Note("She stops. She looks at you for quite a long time, with one eye and then with the other.\n\nThen she uncoils, yard after yard of her, and goes out under the gate and away to the fen. She was lying on something, and she has left it behind.".into()))
    }
}

/// An eel as long as a street, and a very good mother to a bell. `d` is the way to the player.
pub(super) fn hunt(m: &mut Mon, d: (f32, f32), r: &mut Rng, out: &mut Out) -> (f32, f32) {
    let dist = d.0.hypot(d.1).max(0.1);
    let (x, y, w, h) = POOL;
    let inside = |p: (f32, f32)| {
        (
            p.0.clamp(x as f32 * TILE + 14.0, (x + w) as f32 * TILE - 14.0),
            p.1.clamp(y as f32 * TILE + 16.0, (y + h) as f32 * TILE - 6.0),
        )
    };
    let rage = m.hp * 2 < m.max;
    let done = m.t <= 0.0;
    let toward = |m: &Mon, to: (f32, f32), v: f32| {
        let (dx, dy) = (to.0 - m.x, to.1 - m.y);
        let l = dx.hypot(dy);
        if l < 3.0 {
            (0.0, 0.0)
        } else {
            (dx / l * v.min(l * 8.0), dy / l * v.min(l * 8.0))
        }
    };
    m.z = 0.0;
    if m.fed > 0.0 {
        // aground: all she can do is thrash
        if (m.fed * 0.4) as i32 != ((m.fed + 1.0 / 60.0) * 0.4) as i32 && m.fed < DRAINED - 1.0 {
            out.ring(m, if rage { 9 } else { 7 }, r.f(), 58.0, 1.6);
            out.sfx = Some("shoot")
        }
        return (0.0, 0.0);
    }
    match m.state {
        // under the water, and always on your side of it
        GONE => {
            let to = inside((m.x + d.0, m.y + d.1));
            if done && dist < 110.0 {
                m.what = if dist < 62.0 && r.chance(0.35) { 2 } else { r.pick(&[0, 0, 1]) };
                m.go(WIND, [0.7, 0.75, 0.95][m.what as usize]);
                out.sfx = Some("gather");
                return (0.0, 0.0);
            }
            toward(m, to, if rage { 120.0 } else { 92.0 })
        }
        WIND => {
            if done {
                match m.what {
                    0 => {
                        let far = (dist + 14.0).min(104.0);
                        (m.vx, m.vy) = (d.0 / dist * far / 0.4, d.1 / dist * far / 0.4);
                        m.go(STRIKE, 0.4);
                        out.sfx = Some("whoosh")
                    }
                    1 => {
                        let n = if rage { 3 } else { 2 };
                        (-n..=n).for_each(|j| out.shot(m, d.1.atan2(d.0) + j as f32 * 0.24, 92.0, 2.0));
                        out.sfx = Some("shoot");
                        m.go(REST, 1.0)
                    }
                    _ => {
                        out.thump = Some(74.0);
                        out.fx.push(("slam", m.x, m.y));
                        out.sfx = Some("rockbreak");
                        m.go(REST, 1.2)
                    }
                }
            }
            (0.0, 0.0)
        }
        STRIKE => {
            m.z = (m.part() * PI).sin() * 10.0;
            if done {
                m.z = 0.0;
                if m.what == 9 {
                    m.go(GONE, if rage { 0.7 } else { 1.3 })
                } else {
                    m.go(REST, if rage { 1.3 } else { 1.7 })
                }
                return (0.0, 0.0);
            }
            (m.vx, m.vy)
        }
        // stretched out on the bricks: the time to hit her
        _ => {
            if done {
                let to = inside((m.x, m.y));
                let l = (to.0 - m.x, to.1 - m.y);
                (m.vx, m.vy) = (l.0 / 0.45, l.1 / 0.45);
                m.what = 9;
                m.go(STRIKE, 0.45)
            }
            (0.0, 0.0)
        }
    }
}

/// Something with a great many teeth, in the water. Without any water it's only embarrassed.
pub(super) fn lurk(m: &mut Mon, d: (f32, f32), wet: bool, free: bool, r: &mut Rng, out: &mut Out) -> (f32, f32) {
    let dist = d.0.hypot(d.1).max(0.1);
    let u = (d.0 / dist, d.1 / dist);
    let done = m.t <= 0.0;
    match m.state {
        WIND => {
            if done {
                let far = (dist + 10.0).min(78.0);
                (m.vx, m.vy) = (u.0 * far / 0.42, u.1 * far / 0.42);
                m.go(STRIKE, 0.42);
                out.sfx = Some("whoosh")
            }
            (0.0, 0.0)
        }
        STRIKE => {
            m.z = (m.part() * PI).sin() * if m.what == 9 { 8.0 } else { 15.0 };
            if done {
                m.z = 0.0;
                if m.what == 9 {
                    m.what = 0;
                    m.go(ROAM, 1.0 + r.f())
                } else {
                    m.go(REST, 1.2)
                }
                return (0.0, 0.0);
            }
            (m.vx, m.vy)
        }
        _ if wet => {
            if m.state == REST {
                m.go(ROAM, 0.6)
            }
            if done && dist < 64.0 && free {
                m.what = 0;
                m.go(WIND, 0.55);
                out.sfx = Some("gather");
                return (0.0, 0.0);
            }
            let s = m.k().speed;
            if dist < 120.0 {
                (u.0 * s, u.1 * s)
            } else {
                ((m.home.0 - m.x).clamp(-20.0, 20.0), (m.home.1 - m.y).clamp(-20.0, 20.0))
            }
        }
        // on the bricks: back where it came from, or as near as it can flop
        _ => {
            m.state = REST;
            m.z = (m.anim * 11.0).sin().max(0.0) * 3.0;
            if done {
                let (dx, dy) = (m.home.0 - m.x, m.home.1 - m.y);
                let l = dx.hypot(dy);
                if l > 6.0 {
                    let far = l.min(84.0);
                    (m.vx, m.vy) = (dx / l * far / 0.5, dy / l * far / 0.5);
                    m.what = 9;
                    m.go(STRIKE, 0.5)
                } else {
                    m.go(REST, 1.0)
                }
            }
            (0.0, 0.0)
        }
    }
}

/// A ball of nails and old chain. It can only go in straight lines, but it means them.
pub(super) fn roll(m: &mut Mon, d: (f32, f32), free: bool, r: &mut Rng, out: &mut Out) -> (f32, f32) {
    let dist = d.0.hypot(d.1).max(0.1);
    let u = (d.0 / dist, d.1 / dist);
    let (s, done) = (m.k().speed, m.t <= 0.0);
    match m.state {
        WIND => {
            if done {
                (m.vx, m.vy) = (u.0 * s * 4.2, u.1 * s * 4.2);
                m.go(STRIKE, 1.0);
                out.sfx = Some("whoosh")
            }
            (-u.0 * 10.0, -u.1 * 10.0)
        }
        STRIKE => {
            if done {
                m.go(REST, 1.1)
            }
            (m.vx, m.vy)
        }
        REST => {
            if done {
                m.go(ROAM, 0.8 + r.f() * 0.8)
            }
            (0.0, 0.0)
        }
        _ => {
            if done && dist < 120.0 && free {
                m.go(WIND, 0.65);
                out.sfx = Some("gather")
            } else if (40.0..170.0).contains(&dist) {
                return (u.0 * s, u.1 * s);
            }
            (0.0, 0.0)
        }
    }
}
